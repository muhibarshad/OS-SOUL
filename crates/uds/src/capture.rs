//! Reading the machine: installed packages, tracked dotfiles, desktop settings.

use crate::config::{Paths, Settings};
use crate::model::{FileRecord, OsInfo, Package};
use crate::store::Store;
use anyhow::Result;
use chrono::{DateTime, Utc};
use globset::{Glob, GlobSet, GlobSetBuilder};
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

/// Files that must never be captured as plain dotfiles. They go to the
/// encrypted vault instead.
const SECRET_PATTERNS: &[&str] = &[
    "**/.ssh/id_*",
    "**/.ssh/*_key",
    "**/.ssh/*.pem",
    "**/.gnupg/**",
    "**/.aws/credentials",
    "**/*.pem",
    "**/*.key",
    "**/.netrc",
    "**/.git-credentials",
    "**/.npmrc",
    "**/.pypirc",
    "**/.docker/config.json",
    "**/.kube/config",
    "**/.env",
];

pub fn secret_globs() -> GlobSet {
    build_globs(SECRET_PATTERNS.iter().copied())
}

pub fn build_globs<'a>(patterns: impl Iterator<Item = &'a str>) -> GlobSet {
    let mut b = GlobSetBuilder::new();
    for p in patterns
        .map(str::trim)
        .filter(|p| !p.is_empty() && !p.starts_with('#'))
    {
        if let Ok(g) = Glob::new(p) {
            b.add(g);
        }
    }
    b.build().unwrap_or_else(|_| GlobSet::empty())
}

pub fn os_info() -> OsInfo {
    let mut info = OsInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        ..Default::default()
    };
    if let Ok(raw) = std::fs::read_to_string("/etc/os-release") {
        for line in raw.lines() {
            if let Some(v) = line.strip_prefix("NAME=") {
                info.os = v.trim_matches('"').to_string();
            } else if let Some(v) = line.strip_prefix("VERSION_ID=") {
                info.os_version = Some(v.trim_matches('"').to_string());
            }
        }
    }
    info.kernel_version = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string());
    info
}

pub fn hostname() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "localhost".to_string())
}

// ---------------------------------------------------------------- packages

async fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let fut = Command::new(cmd).args(args).kill_on_drop(true).output();
    let out = tokio::time::timeout(Duration::from_secs(60), fut)
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn pkg(manager: &str, name: &str, version: &str, now: DateTime<Utc>) -> Package {
    Package {
        name: name.to_string(),
        version: version.to_string(),
        manager: manager.to_string(),
        installed_at: now,
        snapshot_id: String::new(),
        description: None,
        size: None,
        installation_type: "manual".to_string(),
        architecture: None,
        remote: None,
        channel: None,
    }
}

/// `dpkg-query -W -f '${Package}\t${Version}\t${Installed-Size}\t${Architecture}\t${binary:Summary}\n'`
/// filtered to the packages the user installed on purpose (`apt-mark showmanual`).
pub fn parse_apt(dpkg: &str, manual: &str, now: DateTime<Utc>) -> Vec<Package> {
    let manual: HashSet<&str> = manual
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut out = Vec::new();
    for line in dpkg.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 2 || !manual.contains(cols[0]) {
            continue;
        }
        let mut p = pkg("apt", cols[0], cols[1], now);
        p.size = cols
            .get(2)
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|kb| kb * 1024);
        p.architecture = cols.get(3).map(|s| s.to_string()).filter(|s| !s.is_empty());
        p.description = cols.get(4).map(|s| s.to_string()).filter(|s| !s.is_empty());
        out.push(p);
    }
    out
}

/// `snap list`: Name Version Rev Tracking Publisher Notes. Base snaps are skipped.
pub fn parse_snap(raw: &str, now: DateTime<Utc>) -> Vec<Package> {
    raw.lines()
        .skip(1)
        .filter_map(|l| {
            let cols: Vec<&str> = l.split_whitespace().collect();
            if cols.len() < 4 {
                return None;
            }
            let notes = cols.get(5).copied().unwrap_or("-");
            if notes.contains("base") || notes.contains("snapd") || cols[0] == "snapd" {
                return None;
            }
            let mut p = pkg("snap", cols[0], cols[1], now);
            p.channel = Some(cols[3].to_string());
            if notes.contains("classic") {
                p.installation_type = "manual".into();
                p.remote = Some("classic".into());
            }
            Some(p)
        })
        .collect()
}

/// `flatpak list --app --columns=application,version,origin`
pub fn parse_flatpak(raw: &str, now: DateTime<Utc>) -> Vec<Package> {
    raw.lines()
        .filter_map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            let name = cols.first()?.trim();
            if name.is_empty() || name == "Application ID" {
                return None;
            }
            let mut p = pkg(
                "flatpak",
                name,
                cols.get(1).map(|s| s.trim()).unwrap_or(""),
                now,
            );
            p.remote = cols
                .get(2)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            Some(p)
        })
        .collect()
}

/// `python3 -m pip list --user --format=json`
pub fn parse_pip(raw: &str, now: DateTime<Utc>) -> Vec<Package> {
    let v: serde_json::Value = serde_json::from_str(raw).unwrap_or_default();
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|e| {
                    Some(pkg(
                        "pip",
                        e.get("name")?.as_str()?,
                        e.get("version")?.as_str()?,
                        now,
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `npm ls -g --depth=0 --json`
pub fn parse_npm(raw: &str, now: DateTime<Utc>) -> Vec<Package> {
    let v: serde_json::Value = serde_json::from_str(raw).unwrap_or_default();
    let Some(deps) = v.get("dependencies").and_then(|d| d.as_object()) else {
        return vec![];
    };
    deps.iter()
        .filter(|(name, _)| !matches!(name.as_str(), "npm" | "corepack"))
        .map(|(name, info)| {
            pkg(
                "npm",
                name,
                info.get("version").and_then(|v| v.as_str()).unwrap_or(""),
                now,
            )
        })
        .collect()
}

/// `cargo install --list`: `ripgrep v14.1.0:` lines followed by indented binaries.
pub fn parse_cargo(raw: &str, now: DateTime<Utc>) -> Vec<Package> {
    raw.lines()
        .filter(|l| !l.starts_with(char::is_whitespace) && l.ends_with(':'))
        .filter_map(|l| {
            let mut parts = l.trim_end_matches(':').split_whitespace();
            let name = parts.next()?;
            let version = parts.next().unwrap_or("").trim_start_matches('v');
            Some(pkg("cargo", name, version, now))
        })
        .collect()
}

/// `brew list --versions`
pub fn parse_brew(raw: &str, now: DateTime<Utc>) -> Vec<Package> {
    raw.lines()
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let name = parts.next()?;
            Some(pkg("brew", name, parts.last().unwrap_or(""), now))
        })
        .collect()
}

/// Capture every enabled package manager that exists on this machine.
/// `UDS_PACKAGES_FROM=<file.json>` replaces the real scan with a fixed list
/// (used by tests and demos).
pub async fn capture_packages(settings: &Settings) -> (Vec<Package>, Vec<String>) {
    let now = Utc::now();
    if let Some(file) = std::env::var_os("UDS_PACKAGES_FROM") {
        return match std::fs::read_to_string(&file)
            .map(|raw| serde_json::from_str::<Vec<Package>>(&raw))
        {
            Ok(Ok(list)) => (list, vec![]),
            _ => (
                vec![],
                vec![format!("could not read {}", Path::new(&file).display())],
            ),
        };
    }
    let enabled = |m: &str| settings.tracking.package_managers.iter().any(|x| x == m);
    let mut out = Vec::new();
    let mut warnings = Vec::new();

    if enabled("apt") {
        let fmt = "${Package}\t${Version}\t${Installed-Size}\t${Architecture}\t${binary:Summary}\n";
        if let (Some(dpkg), Some(manual)) = (
            run("dpkg-query", &["-W", "-f", fmt]).await,
            run("apt-mark", &["showmanual"]).await,
        ) {
            out.extend(parse_apt(&dpkg, &manual, now));
        }
    }
    if enabled("snap") {
        if let Some(raw) = run("snap", &["list"]).await {
            out.extend(parse_snap(&raw, now));
        }
    }
    if enabled("flatpak") {
        if let Some(raw) = run(
            "flatpak",
            &["list", "--app", "--columns=application,version,origin"],
        )
        .await
        {
            out.extend(parse_flatpak(&raw, now));
        }
    }
    if enabled("pip") {
        if let Some(raw) = run(
            "python3",
            &[
                "-m",
                "pip",
                "list",
                "--user",
                "--format=json",
                "--disable-pip-version-check",
            ],
        )
        .await
        {
            out.extend(parse_pip(&raw, now));
        }
    }
    if enabled("npm") {
        // npm exits non-zero on peer-dep warnings, so read stdout even then.
        let fut = Command::new("npm")
            .args(["ls", "-g", "--depth=0", "--json"])
            .kill_on_drop(true)
            .output();
        if let Ok(Ok(o)) = tokio::time::timeout(Duration::from_secs(60), fut).await {
            out.extend(parse_npm(&String::from_utf8_lossy(&o.stdout), now));
        }
    }
    if enabled("cargo") {
        if let Some(raw) = run("cargo", &["install", "--list"]).await {
            out.extend(parse_cargo(&raw, now));
        }
    }
    if enabled("brew") {
        if let Some(raw) = run("brew", &["list", "--versions"]).await {
            out.extend(parse_brew(&raw, now));
        }
    }
    if out.is_empty() {
        warnings.push("no package manager returned packages".to_string());
    }
    out.sort_by(|a, b| a.key().cmp(&b.key()));
    out.dedup_by(|a, b| a.key() == b.key());
    (out, warnings)
}

// ---------------------------------------------------------------- files

pub struct FileFilter {
    ignore: GlobSet,
    secrets: GlobSet,
    max_bytes: u64,
    include_binary: bool,
}

impl FileFilter {
    pub fn new(settings: &Settings) -> Self {
        Self {
            ignore: build_globs(settings.tracking.udsignore_patterns.lines()),
            secrets: secret_globs(),
            max_bytes: (settings.tracking.max_file_size_mb.max(0.0) * 1024.0 * 1024.0) as u64,
            include_binary: settings.tracking.binary_file_handling == "include",
        }
    }

    /// Should this path (absolute) be skipped by name alone?
    pub fn skip_path(&self, abs: &Path) -> bool {
        self.ignore.is_match(abs) || self.secrets.is_match(abs)
    }

    pub fn is_secret(&self, abs: &Path) -> bool {
        self.secrets.is_match(abs)
    }
}

pub fn looks_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(8000).any(|b| *b == 0) || std::str::from_utf8(bytes).is_err()
}

/// Walk the tracked paths and store every file's content in the object store.
pub fn capture_files(
    paths: &Paths,
    store: &Store,
    settings: &Settings,
) -> Result<(Vec<FileRecord>, Vec<String>)> {
    let filter = FileFilter::new(settings);
    let mut records = Vec::new();
    let mut warnings = Vec::new();
    let mut seen = HashSet::new();
    for tracked in &settings.tracking.tracked_directories {
        let Ok(root) = paths.from_display(tracked) else {
            continue;
        };
        if !root.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(&root)
            .follow_links(false)
            .max_depth(8)
        {
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_file() {
                continue;
            }
            let abs = entry.path();
            if filter.skip_path(abs) {
                continue;
            }
            let Some(display) = paths.to_display(abs) else {
                continue;
            };
            if !seen.insert(display.clone()) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.len() > filter.max_bytes {
                warnings.push(format!("{display} skipped: larger than the size limit"));
                continue;
            }
            let bytes = match std::fs::read(abs) {
                Ok(b) => b,
                Err(e) => {
                    warnings.push(format!("{display} unreadable: {e}"));
                    continue;
                }
            };
            let is_binary = looks_binary(&bytes);
            if is_binary && !filter.include_binary {
                continue;
            }
            let hash = store.put_object(&bytes)?;
            records.push(FileRecord {
                path: display,
                hash,
                size: bytes.len() as u64,
                mode: file_mode(&meta),
                modified: meta
                    .modified()
                    .map(DateTime::<Utc>::from)
                    .unwrap_or_else(|_| Utc::now()),
                is_binary,
            });
        }
    }
    records.sort_by(|a, b| a.path.cmp(&b.path));
    Ok((records, warnings))
}

#[cfg(unix)]
fn file_mode(meta: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o777
}
#[cfg(not(unix))]
fn file_mode(_: &std::fs::Metadata) -> u32 {
    0o644
}

/// GNOME/dconf desktop settings (keyboard shortcuts, theme, dock, ...).
pub async fn capture_desktop(store: &Store) -> Option<FileRecord> {
    if std::env::var_os("UDS_SKIP_DESKTOP").is_some() {
        return None;
    }
    let dump = run("dconf", &["dump", "/"]).await?;
    if dump.trim().is_empty() {
        return None;
    }
    let hash = store.put_object(dump.as_bytes()).ok()?;
    Some(FileRecord {
        path: "dconf:/".into(),
        hash,
        size: dump.len() as u64,
        mode: 0o644,
        modified: Utc::now(),
        is_binary: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_apt_manual_only() {
        let dpkg = "git\t1:2.43.0-1\t42000\tamd64\tfast VCS\nlibc6\t2.39\t100\tamd64\tlibc\n";
        let pk = parse_apt(dpkg, "git\n", Utc::now());
        assert_eq!(pk.len(), 1);
        assert_eq!(pk[0].name, "git");
        assert_eq!(pk[0].version, "1:2.43.0-1");
        assert_eq!(pk[0].size, Some(42000 * 1024));
        assert_eq!(pk[0].description.as_deref(), Some("fast VCS"));
    }

    #[test]
    fn parses_other_managers() {
        let now = Utc::now();
        let snap = "Name Version Rev Tracking Publisher Notes\ncore22 2024 1 latest/stable canonical base\ncode 1.95 170 latest/stable vscode classic\n";
        let s = parse_snap(snap, now);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].name, "code");
        let c = parse_cargo("ripgrep v14.1.0:\n    rg\nbat v0.24.0:\n    bat\n", now);
        assert_eq!(
            c.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            ["ripgrep", "bat"]
        );
        assert_eq!(c[0].version, "14.1.0");
        let n = parse_npm(
            r#"{"dependencies":{"npm":{"version":"10"},"typescript":{"version":"5.6.3"}}}"#,
            now,
        );
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].version, "5.6.3");
        let p = parse_pip(r#"[{"name":"httpie","version":"3.2.2"}]"#, now);
        assert_eq!(p[0].name, "httpie");
        let f = parse_flatpak("org.gimp.GIMP\t2.10.38\tflathub\n", now);
        assert_eq!(f[0].remote.as_deref(), Some("flathub"));
        let b = parse_brew("jq 1.7.1\nwget 1.24 1.25\n", now);
        assert_eq!(b[1].version, "1.25");
    }

    #[test]
    fn secrets_are_never_dotfiles() {
        let g = secret_globs();
        assert!(g.is_match("/home/me/.ssh/id_ed25519"));
        assert!(g.is_match("/home/me/.aws/credentials"));
        assert!(!g.is_match("/home/me/.ssh/config"));
        assert!(!g.is_match("/home/me/.bashrc"));
    }
}
