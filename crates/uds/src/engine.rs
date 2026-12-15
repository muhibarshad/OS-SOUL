//! The engine ties capture, storage, restore, sync and the vault together.
//! The CLI and the HTTP daemon both drive it.

use crate::capture::{self, FileFilter};
use crate::config::{set_private, write_atomic, Paths, Settings};
use crate::model::*;
use crate::store::{MachineIdentity, MachineRecord, Store};
use crate::sync::Git;
use crate::vault::{Vault, VaultSession};
use anyhow::{bail, Context, Result};
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize)]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: String,
    pub data: Value,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Default, Clone)]
pub struct SyncState {
    pub state: String,
    pub last_sync: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub progress: Option<u8>,
}

pub struct Engine {
    pub paths: Paths,
    pub store: Store,
    pub identity: MachineIdentity,
    pub settings: RwLock<Settings>,
    pub events: broadcast::Sender<Event>,
    pub started: Instant,
    pub sync_state: Mutex<SyncState>,
    pub vault_session: Mutex<VaultSession>,
    pub watching: std::sync::atomic::AtomicUsize,
    capture_lock: tokio::sync::Mutex<()>,
    sync_lock: tokio::sync::Mutex<()>,
    pub settings_version: tokio::sync::watch::Sender<u64>,
}

pub type SharedEngine = Arc<Engine>;

fn short_id(prefix: &str) -> String {
    format!(
        "{prefix}_{}_{}",
        Utc::now().format("%Y%m%dT%H%M%S"),
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    )
}

impl Engine {
    pub fn open(paths: Paths) -> Result<SharedEngine> {
        let store = Store::new(paths.clone())?;
        let identity = store.identity()?;
        let mut settings = Settings::load(&paths)?;
        if settings.general.machine_name.is_empty() {
            settings.general.machine_name =
                std::env::var("UDS_MACHINE_NAME").unwrap_or_else(|_| capture::hostname());
        }
        let last_sync = std::fs::read_to_string(paths.data.join("last_sync"))
            .ok()
            .and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
            .map(|d| d.with_timezone(&Utc));
        let (events, _) = broadcast::channel(512);
        let (settings_version, _) = tokio::sync::watch::channel(0);
        let engine = Arc::new(Engine {
            paths,
            store,
            identity,
            settings: RwLock::new(settings),
            events,
            started: Instant::now(),
            sync_state: Mutex::new(SyncState {
                state: "idle".into(),
                last_sync,
                ..Default::default()
            }),
            vault_session: Mutex::new(VaultSession::default()),
            watching: Default::default(),
            capture_lock: Default::default(),
            sync_lock: Default::default(),
            settings_version,
        });
        engine.publish_machine_record()?;
        Ok(engine)
    }

    pub fn machine_id(&self) -> &str {
        &self.identity.machine_id
    }

    pub fn settings(&self) -> Settings {
        self.settings.read().unwrap().clone()
    }

    pub fn machine_name(&self) -> String {
        self.settings.read().unwrap().general.machine_name.clone()
    }

    pub fn emit(&self, kind: &str, data: Value) {
        let _ = self.events.send(Event {
            kind: kind.into(),
            data,
            timestamp: Utc::now(),
        });
    }

    fn publish_machine_record(&self) -> Result<()> {
        let last_sync = self.sync_state.lock().unwrap().last_sync;
        self.store.write_machine_record(&MachineRecord {
            id: self.machine_id().to_string(),
            hostname: self.machine_name(),
            os: capture::os_info(),
            last_seen: Utc::now(),
            last_sync,
        })
    }

    fn log(
        &self,
        kind: &str,
        started: Instant,
        status: &str,
        message: impl Into<String>,
        snapshot_id: Option<String>,
    ) {
        let ev = ActivityEvent {
            id: short_id("act"),
            kind: kind.into(),
            timestamp: Utc::now(),
            duration: (started.elapsed().as_secs_f64() * 100.0).round() / 100.0,
            status: status.into(),
            message: Some(message.into()),
            snapshot_id,
        };
        let _ = self.store.log_activity(&ev);
    }

    // ---------------------------------------------------------------- settings

    pub fn update_settings(&self, patch: &Value) -> Result<Settings> {
        let next = self.settings().merged(patch)?;
        next.save(&self.paths)?;
        *self.settings.write().unwrap() = next.clone();
        self.settings_version.send_modify(|v| *v += 1);
        let _ = self.publish_machine_record();
        Ok(next.redacted())
    }

    pub fn reset_settings(&self) -> Result<Settings> {
        let mut s = Settings::default();
        s.general.machine_name = self.machine_name();
        s.save(&self.paths)?;
        *self.settings.write().unwrap() = s.clone();
        self.settings_version.send_modify(|v| *v += 1);
        Ok(s.redacted())
    }

    // ---------------------------------------------------------------- snapshots

    pub async fn create_snapshot(
        &self,
        message: Option<String>,
        tags: Vec<String>,
    ) -> Result<Snapshot> {
        let _guard = self.capture_lock.lock().await;
        let started = Instant::now();
        self.emit("snapshot_started", json!({}));
        match self.capture_inner(message, tags).await {
            Ok(snap) => {
                self.log(
                    "capture",
                    started,
                    "completed",
                    format!(
                        "Captured {} files and {} packages",
                        snap.file_count, snap.package_count
                    ),
                    Some(snap.id.clone()),
                );
                self.emit("snapshot_completed", json!({ "snapshot": snap }));
                Ok(snap)
            }
            Err(e) => {
                self.log("capture", started, "failed", e.to_string(), None);
                self.emit("snapshot_failed", json!({ "error": e.to_string() }));
                Err(e)
            }
        }
    }

    async fn capture_inner(&self, message: Option<String>, tags: Vec<String>) -> Result<Snapshot> {
        let settings = self.settings();
        let progress = |p: u8, stage: &str| {
            self.emit(
                "snapshot_progress",
                json!({ "progress": p, "stage": stage }),
            )
        };

        progress(5, "Reading installed packages");
        let (mut packages, mut warnings) = capture::capture_packages(&settings).await;

        progress(50, "Reading tracked files");
        let store = self.store.clone();
        let paths = self.paths.clone();
        let s2 = settings.clone();
        let (mut files, file_warnings) =
            tokio::task::spawn_blocking(move || capture::capture_files(&paths, &store, &s2))
                .await??;
        warnings.extend(file_warnings);

        if settings.tracking.capture_desktop {
            progress(80, "Reading desktop settings");
            if let Some(rec) = capture::capture_desktop(&self.store).await {
                files.push(rec);
            }
        }

        progress(90, "Comparing with the previous snapshot");
        let previous = self
            .store
            .manifests(Some(self.machine_id()))
            .into_iter()
            .next();
        let id = short_id("snap");
        let now = Utc::now();
        // Keep the first time each package was seen as its install date.
        let first_seen: HashMap<(String, String), DateTime<Utc>> = previous
            .as_ref()
            .map(|p| {
                p.packages
                    .iter()
                    .map(|k| (k.key(), k.installed_at))
                    .collect()
            })
            .unwrap_or_default();
        for p in packages.iter_mut() {
            p.snapshot_id = id.clone();
            p.installed_at = first_seen.get(&p.key()).copied().unwrap_or(now);
        }

        let mut by_manager = BTreeMap::new();
        for p in &packages {
            *by_manager.entry(p.manager.clone()).or_insert(0) += 1;
        }
        let (diff_summary, top_changed) = match &previous {
            Some(prev) => {
                let d = diff_parts(&prev.packages, &packages, &prev.files, &files, "", "");
                let mut changed: Vec<String> =
                    d.modified_files.iter().map(|f| f.path.clone()).collect();
                changed.extend(d.added_files.iter().map(|f| f.path.clone()));
                changed.truncate(10);
                (
                    Some(DiffSummary {
                        added_packages: d.added_packages.len(),
                        removed_packages: d.removed_packages.len(),
                        modified_files: d.modified_files.len()
                            + d.added_files.len()
                            + d.removed_files.len(),
                    }),
                    changed,
                )
            }
            None => (
                None,
                files.iter().take(10).map(|f| f.path.clone()).collect(),
            ),
        };

        let default_msg = settings.general.default_snapshot_message.clone();
        let snapshot = Snapshot {
            id: id.clone(),
            timestamp: now,
            message: Some(
                message
                    .filter(|m| !m.trim().is_empty())
                    .unwrap_or(default_msg),
            ),
            machine_id: self.machine_id().to_string(),
            machine_name: settings.general.machine_name.clone(),
            size: files.iter().map(|f| f.size).sum(),
            file_count: files.len(),
            package_count: packages.len(),
            status: "completed".into(),
            sync_status: "pending".into(),
            git_commit: None,
            tags: tags
                .into_iter()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect(),
            packages_by_manager: by_manager,
            top_changed_files: top_changed,
            diff_summary,
        };
        warnings.truncate(50);
        let manifest = Manifest {
            format: MANIFEST_FORMAT,
            snapshot: snapshot.clone(),
            os: capture::os_info(),
            packages,
            files,
            warnings,
        };
        self.store.save_manifest(&manifest)?;
        let _ = self.publish_machine_record();
        progress(100, "Done");
        Ok(self.decorate(snapshot))
    }

    /// Fill in sync_status: snapshots of this machine are synced once a sync
    /// finished after they were taken; snapshots of other machines came from sync.
    fn decorate(&self, mut s: Snapshot) -> Snapshot {
        let last = self.sync_state.lock().unwrap().last_sync;
        s.sync_status = if s.machine_id != self.machine_id()
            || last.map(|l| l >= s.timestamp).unwrap_or(false)
        {
            "synced".into()
        } else {
            "pending".into()
        };
        s
    }

    pub fn snapshots(&self, machine: Option<&str>) -> Vec<Snapshot> {
        self.store
            .manifests(machine)
            .into_iter()
            .map(|m| self.decorate(m.snapshot))
            .collect()
    }

    pub fn snapshot(&self, id: &str) -> Result<Snapshot> {
        Ok(self.decorate(self.store.manifest(id)?.snapshot))
    }

    pub fn latest(&self, machine: Option<&str>) -> Option<Manifest> {
        self.store
            .manifests(Some(machine.unwrap_or(self.machine_id())))
            .into_iter()
            .next()
    }

    pub fn delete_snapshot(&self, id: &str) -> Result<()> {
        let m = self.store.manifest(id)?;
        if m.snapshot.machine_id != self.machine_id() {
            bail!("only snapshots of this machine can be deleted here");
        }
        self.store.delete_manifest(id)
    }

    pub fn diff(&self, a: &str, b: &str) -> Result<SnapshotComparison> {
        let ma = self.store.manifest(a)?;
        let mb = self.store.manifest(b)?;
        let d = diff_parts(&ma.packages, &mb.packages, &ma.files, &mb.files, a, b);
        Ok(SnapshotComparison {
            snapshot_a: self.decorate(ma.snapshot),
            snapshot_b: self.decorate(mb.snapshot),
            ..d
        })
    }

    // ---------------------------------------------------------------- files

    pub fn file_tree(&self, id: &str) -> Result<Vec<FileTreeNode>> {
        let m = self.store.manifest(id)?;
        Ok(build_tree(&m.files, id))
    }

    fn record<'m>(m: &'m Manifest, path: &str) -> Result<&'m FileRecord> {
        m.files
            .iter()
            .find(|f| f.path == path)
            .with_context(|| format!("{path} is not in this snapshot"))
    }

    pub fn file_bytes(&self, id: &str, path: &str) -> Result<Vec<u8>> {
        let m = self.store.manifest(id)?;
        let rec = Self::record(&m, path)?;
        self.store.get_object(&rec.hash)
    }

    pub fn file_content(&self, id: &str, path: &str) -> Result<FileContent> {
        let m = self.store.manifest(id)?;
        let rec = Self::record(&m, path)?;
        let bytes = self.store.get_object(&rec.hash)?;
        Ok(to_content(path, &bytes, rec.modified))
    }

    pub fn live_file(&self, path: &str) -> Result<FileContent> {
        let abs = self.paths.from_display(path)?;
        self.ensure_tracked(&abs)?;
        let bytes = std::fs::read(&abs)
            .with_context(|| format!("{path} does not exist on this machine"))?;
        let modified = std::fs::metadata(&abs)?
            .modified()
            .map(DateTime::<Utc>::from)
            .unwrap_or_else(|_| Utc::now());
        Ok(to_content(path, &bytes, modified))
    }

    fn ensure_tracked(&self, abs: &std::path::Path) -> Result<()> {
        let settings = self.settings();
        let filter = FileFilter::new(&settings);
        if filter.is_secret(abs) {
            bail!("secret files are handled by the vault, not as dotfiles");
        }
        let tracked = settings
            .tracking
            .tracked_directories
            .iter()
            .filter_map(|t| self.paths.from_display(t).ok())
            .any(|root| abs.starts_with(&root));
        if !tracked {
            bail!("only tracked paths can be read or written");
        }
        Ok(())
    }

    pub fn write_live_file(&self, path: &str, content: &str) -> Result<()> {
        let abs = self.paths.from_display(path)?;
        self.ensure_tracked(&abs)?;
        if abs.exists() {
            let backup = self.paths.data.join("backups").join(short_id("edit"));
            let rel = crate::config::safe_relative(path)?;
            let dest = backup.join(&rel);
            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::copy(&abs, &dest)?;
        }
        write_atomic(&abs, content.as_bytes())?;
        self.emit(
            "file_changed",
            json!({ "path": path, "change_type": "modified" }),
        );
        Ok(())
    }

    pub fn file_history(&self, id: &str, path: &str) -> Result<Vec<FileHistoryEntry>> {
        let m = self.store.manifest(id)?;
        let mut all = self.store.manifests(Some(&m.snapshot.machine_id));
        all.reverse(); // oldest first
        let mut prev: Option<String> = None;
        let mut out = Vec::new();
        for s in all {
            let cur = s
                .files
                .iter()
                .find(|f| f.path == path)
                .map(|f| f.hash.clone());
            let change = match (&prev, &cur) {
                (None, Some(_)) => Some("added"),
                (Some(a), Some(b)) if a != b => Some("modified"),
                (Some(_), None) => Some("deleted"),
                _ => None,
            };
            if let Some(c) = change {
                out.push(FileHistoryEntry {
                    commit: s.snapshot.id.clone(),
                    author: s.snapshot.machine_name.clone(),
                    date: s.snapshot.timestamp,
                    message: s.snapshot.message.clone().unwrap_or_default(),
                    changes: c.into(),
                });
            }
            prev = cur;
            if s.snapshot.id == id {
                break;
            }
        }
        out.reverse();
        Ok(out)
    }

    /// Put chosen files from a snapshot back on disk, keeping backups.
    pub fn restore_files(
        &self,
        id: &str,
        paths: &[String],
        backups: bool,
    ) -> Result<(Vec<String>, Option<String>)> {
        let m = self.store.manifest(id)?;
        let backup_dir = backups.then(|| self.paths.data.join("backups").join(short_id("restore")));
        let mut restored = Vec::new();
        for p in paths {
            let rec = Self::record(&m, p)?;
            if rec.path == "dconf:/" {
                bail!("desktop settings are restored with the restore script");
            }
            self.write_record(rec, backup_dir.as_deref())?;
            restored.push(p.clone());
            self.emit(
                "file_changed",
                json!({ "path": p, "change_type": "modified" }),
            );
        }
        let backup_str = backup_dir
            .filter(|d| d.exists())
            .map(|d| d.display().to_string());
        Ok((restored, backup_str))
    }

    fn write_record(&self, rec: &FileRecord, backup_dir: Option<&std::path::Path>) -> Result<bool> {
        let abs = self.paths.from_display(&rec.path)?;
        let bytes = self.store.get_object(&rec.hash)?;
        if let Ok(current) = std::fs::read(&abs) {
            if crate::store::sha256_hex(&current) == rec.hash {
                return Ok(false);
            }
            if let Some(dir) = backup_dir {
                let dest = dir.join(crate::config::safe_relative(&rec.path)?);
                std::fs::create_dir_all(dest.parent().unwrap())?;
                std::fs::write(&dest, &current)?;
            }
        }
        write_atomic(&abs, &bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = rec.mode & 0o777;
            let mode = if mode == 0 { 0o644 } else { mode };
            std::fs::set_permissions(&abs, std::fs::Permissions::from_mode(mode))?;
        }
        Ok(true)
    }

    // ---------------------------------------------------------------- restore

    /// Build (and with dry_run false, apply) a restore of a snapshot onto this
    /// machine. Files are written by the daemon with backups. Missing packages
    /// are collected into a bash script the user runs (installing needs sudo).
    pub async fn restore(
        &self,
        id: &str,
        restore_files: bool,
        restore_packages: bool,
        dry_run: bool,
        backups: bool,
    ) -> Result<RestorePlan> {
        let started = Instant::now();
        let m = self.store.manifest(id)?;
        let op_id = short_id("op");
        if !dry_run {
            self.emit(
                "restore_started",
                json!({ "operation_id": op_id, "snapshot_id": id }),
            );
        }
        let progress = |p: u8, stage: &str| {
            if !dry_run {
                self.emit("restore_progress", json!({ "progress": p, "stage": stage }));
            }
        };

        progress(10, "Comparing files");
        let mut files = Vec::new();
        let mut skipped = Vec::new();
        if restore_files {
            for rec in m.files.iter().filter(|f| f.path != "dconf:/") {
                let abs = self.paths.from_display(&rec.path)?;
                let action = match std::fs::read(&abs) {
                    Ok(cur) if crate::store::sha256_hex(&cur) == rec.hash => "unchanged",
                    Ok(_) => "update",
                    Err(_) => "create",
                };
                if !self.store.has_object(&rec.hash) {
                    skipped.push(format!(
                        "{}: content not synced to this machine yet",
                        rec.path
                    ));
                    continue;
                }
                files.push(PlannedFile {
                    path: rec.path.clone(),
                    action: action.into(),
                    size: rec.size,
                });
            }
        }

        progress(30, "Checking installed packages");
        let mut missing = Vec::new();
        if restore_packages {
            let (installed, _) = capture::capture_packages(&self.settings()).await;
            let have: HashSet<(String, String)> = installed.iter().map(|p| p.key()).collect();
            for p in &m.packages {
                if !have.contains(&p.key()) {
                    missing.push(p.clone());
                }
            }
        }
        let dconf = m
            .files
            .iter()
            .find(|f| f.path == "dconf:/")
            .filter(|_| restore_files);
        let dconf_text = dconf
            .and_then(|r| self.store.get_object(&r.hash).ok())
            .map(|b| String::from_utf8_lossy(&b).into_owned());
        let script = install_script(&m.snapshot, &missing, dconf_text.as_deref());

        let mut plan = RestorePlan {
            id: op_id.clone(),
            snapshot_id: id.to_string(),
            status: if dry_run {
                "pending".into()
            } else {
                "in_progress".into()
            },
            progress: 0,
            started_at: Utc::now(),
            completed_at: None,
            error_message: None,
            dry_run,
            files,
            packages: missing
                .iter()
                .map(|p| PlannedPackage {
                    manager: p.manager.clone(),
                    name: p.name.clone(),
                    version: p.version.clone(),
                })
                .collect(),
            script,
            backup_dir: None,
            skipped,
        };

        if !dry_run {
            let backup_dir = backups.then(|| self.paths.data.join("backups").join(&op_id));
            let todo: Vec<FileRecord> = m
                .files
                .iter()
                .filter(|f| {
                    plan.files
                        .iter()
                        .any(|p| p.path == f.path && p.action != "unchanged")
                })
                .cloned()
                .collect();
            let total = todo.len().max(1);
            let mut failed = Vec::new();
            for (i, rec) in todo.iter().enumerate() {
                if let Err(e) = self.write_record(rec, backup_dir.as_deref()) {
                    failed.push(format!("{}: {e}", rec.path));
                }
                progress(
                    40 + (55 * (i + 1) / total) as u8,
                    &format!("Restoring {}", rec.path),
                );
            }
            plan.backup_dir = backup_dir
                .filter(|d| d.exists())
                .map(|d| d.display().to_string());
            plan.completed_at = Some(Utc::now());
            plan.progress = 100;
            if failed.is_empty() {
                plan.status = "completed".into();
            } else {
                plan.status = "failed".into();
                plan.error_message = Some(failed.join("; "));
            }
            let msg = format!(
                "Restored {} files from {}; {} packages left for the install script",
                todo.len() - failed.len(),
                id,
                plan.packages.len()
            );
            self.log("restore", started, &plan.status, msg, Some(id.to_string()));
            if failed.is_empty() {
                self.emit("restore_completed", json!({ "plan": plan }));
            } else {
                self.emit("restore_failed", json!({ "error": plan.error_message }));
            }
        }
        self.save_plan(&plan)?;
        Ok(plan)
    }

    fn save_plan(&self, plan: &RestorePlan) -> Result<()> {
        let f = self
            .paths
            .data
            .join("restores")
            .join(format!("{}.json", plan.id));
        write_atomic(&f, serde_json::to_string_pretty(plan)?.as_bytes())?;
        set_private(&f);
        Ok(())
    }

    pub fn restore_plan(&self, op_id: &str) -> Result<RestorePlan> {
        if !op_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            bail!("restore operation not found");
        }
        let f = self
            .paths
            .data
            .join("restores")
            .join(format!("{op_id}.json"));
        Ok(serde_json::from_str(
            &std::fs::read_to_string(f).context("restore operation not found")?,
        )?)
    }

    // ---------------------------------------------------------------- packages

    pub fn packages(
        &self,
        snapshot_id: Option<&str>,
        manager: Option<&str>,
        search: Option<&str>,
    ) -> Result<Vec<Package>> {
        let m = match snapshot_id.filter(|s| !s.is_empty()) {
            Some(id) => Some(self.store.manifest(id)?),
            None => self.latest(None),
        };
        let search = search.map(|s| s.to_lowercase());
        Ok(m.map(|m| m.packages)
            .unwrap_or_default()
            .into_iter()
            .filter(|p| manager.map_or(true, |mg| mg.is_empty() || p.manager == mg))
            .filter(|p| {
                search
                    .as_deref()
                    .map_or(true, |q| p.name.to_lowercase().contains(q))
            })
            .collect())
    }

    pub fn package_stats(&self) -> PackageStats {
        let latest = self.latest(None);
        let mut by_manager = BTreeMap::new();
        if let Some(m) = &latest {
            for p in &m.packages {
                *by_manager.entry(p.manager.clone()).or_insert(0) += 1;
            }
        }
        // How many machines have each package (from each machine's latest snapshot).
        let mut seen: BTreeMap<String, (usize, HashSet<String>)> = BTreeMap::new();
        let mut machines_done = HashSet::new();
        for m in self.store.manifests(None) {
            if !machines_done.insert(m.snapshot.machine_id.clone()) {
                continue;
            }
            for p in &m.packages {
                let e = seen.entry(p.name.clone()).or_default();
                e.0 += 1;
                e.1.insert(p.manager.clone());
            }
        }
        let mut most_common: Vec<MostCommon> = seen
            .into_iter()
            .map(|(name, (count, managers))| MostCommon {
                name,
                count,
                managers: managers.into_iter().collect(),
            })
            .collect();
        most_common.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
        most_common.truncate(10);

        let mut growth = Vec::new();
        let mut mine = self.store.manifests(Some(self.machine_id()));
        mine.reverse();
        let mut per_day: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for m in mine {
            per_day.insert(
                m.snapshot.timestamp.format("%Y-%m-%d").to_string(),
                m.snapshot.packages_by_manager.clone(),
            );
        }
        for (date, mgrs) in per_day {
            for (manager, count) in mgrs {
                growth.push(Growth {
                    date: date.clone(),
                    count,
                    manager,
                });
            }
        }
        PackageStats {
            total_packages: latest.map(|m| m.packages.len()).unwrap_or(0),
            by_manager,
            most_common,
            growth_over_time: growth,
        }
    }

    pub fn package_detail(&self, manager: &str, name: &str) -> Result<PackageDetail> {
        let all = self.store.manifests(None);
        let latest = self.latest(None);
        let package = latest
            .iter()
            .flat_map(|m| m.packages.iter())
            .chain(all.iter().flat_map(|m| m.packages.iter()))
            .find(|p| p.manager == manager && p.name == name)
            .cloned()
            .with_context(|| format!("package {manager}/{name} not found"))?;
        let mut history = Vec::new();
        let mut last: Option<String> = None;
        let mut mine: Vec<&Manifest> = all
            .iter()
            .filter(|m| m.snapshot.machine_id == self.machine_id())
            .collect();
        mine.reverse();
        for m in mine {
            if let Some(p) = m
                .packages
                .iter()
                .find(|p| p.manager == manager && p.name == name)
            {
                if last.as_deref() != Some(p.version.as_str()) {
                    history.push(VersionHistoryEntry {
                        version: p.version.clone(),
                        snapshot_id: m.snapshot.id.clone(),
                        timestamp: m.snapshot.timestamp,
                    });
                    last = Some(p.version.clone());
                }
            }
        }
        history.reverse();
        let mut machines: Vec<String> = Vec::new();
        let mut done = HashSet::new();
        for m in &all {
            if done.insert(m.snapshot.machine_id.clone())
                && m.packages
                    .iter()
                    .any(|p| p.manager == manager && p.name == name)
            {
                machines.push(m.snapshot.machine_name.clone());
            }
        }
        Ok(PackageDetail {
            external_links: package_links(manager, name),
            package,
            version_history: history,
            reverse_dependencies: vec![],
            machines,
        })
    }

    // ---------------------------------------------------------------- machines

    pub fn machines(&self) -> Vec<Machine> {
        let all = self.store.manifests(None);
        let mut v: Vec<Machine> = self
            .store
            .machine_records()
            .iter()
            .map(|r| r.to_machine(&all, self.machine_id()))
            .collect();
        v.sort_by(|a, b| {
            b.is_current
                .cmp(&a.is_current)
                .then(b.last_seen.cmp(&a.last_seen))
        });
        v
    }

    pub fn machine(&self, id: &str) -> Result<Machine> {
        self.machines()
            .into_iter()
            .find(|m| m.id == id)
            .with_context(|| format!("machine not found: {id}"))
    }

    pub fn compare_machines(&self, a: &str, b: &str) -> Result<MachineComparison> {
        let ma = self.machine(a)?;
        let mb = self.machine(b)?;
        let pa = self.latest(Some(a)).map(|m| m.packages).unwrap_or_default();
        let pb = self.latest(Some(b)).map(|m| m.packages).unwrap_or_default();
        let ia: HashMap<_, _> = pa.iter().map(|p| (p.key(), p)).collect();
        let ib: HashMap<_, _> = pb.iter().map(|p| (p.key(), p)).collect();
        let only_in_a = pa
            .iter()
            .filter(|p| !ib.contains_key(&p.key()))
            .cloned()
            .collect();
        let only_in_b = pb
            .iter()
            .filter(|p| !ia.contains_key(&p.key()))
            .cloned()
            .collect();
        let mut version_differences = Vec::new();
        let mut common = 0;
        for p in &pa {
            if let Some(q) = ib.get(&p.key()) {
                common += 1;
                if p.version != q.version {
                    version_differences.push(VersionDifference {
                        name: p.name.clone(),
                        manager: p.manager.clone(),
                        version_a: p.version.clone(),
                        version_b: q.version.clone(),
                    });
                }
            }
        }
        Ok(MachineComparison {
            machine_a: ma,
            machine_b: mb,
            only_in_a,
            only_in_b,
            version_differences,
            common_count: common,
        })
    }

    // ---------------------------------------------------------------- status

    pub fn vault(&self) -> Vault<'_> {
        let mins = self
            .settings
            .read()
            .unwrap()
            .vault
            .auto_lock_after_minutes
            .max(1);
        Vault {
            paths: &self.paths,
            auto_lock: Duration::from_secs(mins * 60),
        }
    }

    pub fn status(&self) -> Status {
        let sync = self.sync_state.lock().unwrap().clone();
        let mine = self.store.manifests(Some(self.machine_id()));
        let vault_locked = {
            let mut s = self.vault_session.lock().unwrap();
            self.vault().status(&mut s, "").is_locked
        };
        Status {
            version: VERSION.into(),
            uptime: self.started.elapsed().as_secs(),
            last_sync: sync.last_sync,
            sync_status: if sync.state.is_empty() {
                "idle".into()
            } else {
                sync.state.clone()
            },
            total_snapshots: mine.len(),
            hostname: self.machine_name(),
            machine_id: self.machine_id().into(),
            vault_status: if vault_locked {
                "locked".into()
            } else {
                "unlocked".into()
            },
            total_files: mine.first().map(|m| m.files.len()).unwrap_or(0),
            sync_progress: sync.progress,
            watching: self.watching.load(std::sync::atomic::Ordering::Relaxed),
        }
    }

    pub fn metrics(&self) -> DashboardMetrics {
        let mine = self.store.manifests(Some(self.machine_id()));
        let now = Utc::now();
        let today = now.date_naive();
        let sync = self.sync_state.lock().unwrap().clone();
        let configured = !self.settings.read().unwrap().sync.git_remote_url.is_empty();
        let sync_health = if sync.last_error.is_some() {
            25
        } else if !configured {
            50
        } else {
            match sync.last_sync {
                Some(t) if now - t < ChronoDuration::hours(24) => 100,
                Some(_) => 75,
                None => 50,
            }
        };
        DashboardMetrics {
            total_snapshots: mine.len(),
            snapshots_today: mine
                .iter()
                .filter(|m| m.snapshot.timestamp.date_naive() == today)
                .count(),
            snapshots_this_week: mine
                .iter()
                .filter(|m| now - m.snapshot.timestamp < ChronoDuration::days(7))
                .count(),
            total_files: mine.first().map(|m| m.files.len()).unwrap_or(0),
            total_packages: mine.first().map(|m| m.packages.len()).unwrap_or(0),
            storage_used: self.store.storage_used(),
            sync_health,
        }
    }

    pub fn charts(&self, range: &str) -> Vec<ChartData> {
        let days: i64 = match range {
            "30d" => 30,
            "90d" => 90,
            _ => 7,
        };
        let mut mine = self.store.manifests(Some(self.machine_id()));
        mine.reverse();
        let today = Utc::now().date_naive();
        let mut out = Vec::new();
        let mut carry = (0usize, 0usize);
        for m in mine
            .iter()
            .filter(|m| m.snapshot.timestamp.date_naive() < today - ChronoDuration::days(days - 1))
        {
            carry = (m.files.len(), m.packages.len());
        }
        for i in (0..days).rev() {
            let day = today - ChronoDuration::days(i);
            let that_day: Vec<&Manifest> = mine
                .iter()
                .filter(|m| m.snapshot.timestamp.date_naive() == day)
                .collect();
            if let Some(last) = that_day.last() {
                carry = (last.files.len(), last.packages.len());
            }
            out.push(ChartData {
                date: day.format("%Y-%m-%d").to_string(),
                snapshots: that_day.len(),
                files: carry.0,
                packages: carry.1,
                size: that_day.iter().map(|m| m.snapshot.size).sum(),
            });
        }
        out
    }

    pub fn activity(&self, limit: usize) -> Vec<ActivityEvent> {
        self.store.activity(limit)
    }

    // ---------------------------------------------------------------- sync

    pub fn sync_status(&self) -> SyncStatus {
        let st = self.sync_state.lock().unwrap().clone();
        let settings = self.settings();
        let (ahead, behind) = if self.paths.repo.join(".git").exists() {
            Git {
                repo: &self.paths.repo,
                creds: &settings.sync.git_credentials,
            }
            .ahead_behind()
        } else {
            (0, 0)
        };
        SyncStatus {
            configured: !settings.sync.git_remote_url.is_empty(),
            remote_url: settings.sync.git_remote_url.clone(),
            last_sync: st.last_sync,
            state: if st.state.is_empty() {
                "idle".into()
            } else {
                st.state
            },
            last_error: st.last_error,
            ahead,
            behind,
        }
    }

    fn set_sync(&self, f: impl FnOnce(&mut SyncState)) {
        f(&mut self.sync_state.lock().unwrap());
    }

    /// Commit local snapshots, pull other machines' snapshots and push.
    pub async fn sync(self: &Arc<Self>) -> Result<SyncResult> {
        let _guard = self.sync_lock.lock().await;
        let started = Instant::now();
        self.set_sync(|s| {
            s.state = "syncing".into();
            s.progress = Some(0);
        });
        self.emit("sync_started", json!({}));
        let me = self.clone();
        let res = tokio::task::spawn_blocking(move || me.sync_blocking())
            .await
            .map_err(anyhow::Error::from)
            .and_then(|r| r);
        match res {
            Ok(r) => {
                let now = Utc::now();
                let _ = std::fs::write(self.paths.data.join("last_sync"), now.to_rfc3339());
                self.set_sync(|s| {
                    s.state = "idle".into();
                    s.last_sync = Some(now);
                    s.last_error = None;
                    s.progress = None;
                });
                let kind = if r.pulled && r.pushed {
                    "sync"
                } else if r.pushed {
                    "push"
                } else if r.pulled {
                    "pull"
                } else {
                    "sync"
                };
                self.log(kind, started, "completed", r.message.clone(), None);
                self.emit("sync_completed", json!({ "result": r }));
                Ok(r)
            }
            Err(e) => {
                self.set_sync(|s| {
                    s.state = "error".into();
                    s.last_error = Some(e.to_string());
                    s.progress = None;
                });
                self.log("sync", started, "failed", e.to_string(), None);
                self.emit("sync_failed", json!({ "error": e.to_string() }));
                Err(e)
            }
        }
    }

    fn sync_blocking(&self) -> Result<SyncResult> {
        let settings = self.settings();
        let git = Git {
            repo: &self.paths.repo,
            creds: &settings.sync.git_credentials,
        };
        let progress = |p: u8, stage: &str| {
            self.set_sync(|s| s.progress = Some(p));
            self.emit("sync_progress", json!({ "progress": p, "stage": stage }));
        };
        progress(10, "Preparing the local repository");
        git.init(&settings.general.machine_name)?;
        // Record the sync time we are about to reach in our machine record.
        self.store.write_machine_record(&MachineRecord {
            id: self.machine_id().into(),
            hostname: settings.general.machine_name.clone(),
            os: capture::os_info(),
            last_seen: Utc::now(),
            last_sync: Some(Utc::now()),
        })?;
        progress(30, "Committing local snapshots");
        let commit = git.commit_all(&format!(
            "uds: {} at {}",
            settings.general.machine_name,
            Utc::now().to_rfc3339()
        ))?;
        let (mut pulled, mut pushed) = (false, false);
        let remote = settings.sync.git_remote_url.trim().to_string();
        if !remote.is_empty() {
            progress(50, "Pulling from the remote");
            git.set_remote(&remote)?;
            let (pl, ps) = git.pull_push(&settings)?;
            pulled = pl;
            pushed = ps;
        }
        progress(90, "Updating machines");
        let machines = self.store.machine_records().len();
        let message = if remote.is_empty() {
            "Saved locally. Add a git remote in Settings to sync between machines.".to_string()
        } else {
            format!(
                "{}{} with {} machine(s) in the shared repo",
                if pushed { "Pushed" } else { "Nothing to push" },
                if pulled { " and pulled changes" } else { "" },
                machines
            )
        };
        progress(100, "Done");
        Ok(SyncResult {
            pushed,
            pulled,
            commit: commit.or_else(|| git.head()),
            machines,
            message,
        })
    }

    pub async fn test_remote(&self, url: &str) -> Result<String> {
        let url = url.trim().to_string();
        if url.is_empty() {
            bail!("enter a git remote URL first");
        }
        if url.starts_with('-') {
            bail!("invalid remote URL");
        }
        let creds = self.settings().sync.git_credentials;
        let repo = self.paths.repo.clone();
        tokio::task::spawn_blocking(move || {
            Git {
                repo: &repo,
                creds: &creds,
            }
            .test_remote(&url)
        })
        .await?
    }
}

// -------------------------------------------------------------------- helpers

pub fn diff_parts(
    pa: &[Package],
    pb: &[Package],
    fa: &[FileRecord],
    fb: &[FileRecord],
    ida: &str,
    idb: &str,
) -> SnapshotComparison {
    let ia: HashMap<_, _> = pa.iter().map(|p| (p.key(), p)).collect();
    let ib: HashMap<_, _> = pb.iter().map(|p| (p.key(), p)).collect();
    let added_packages = pb
        .iter()
        .filter(|p| !ia.contains_key(&p.key()))
        .cloned()
        .collect();
    let removed_packages = pa
        .iter()
        .filter(|p| !ib.contains_key(&p.key()))
        .cloned()
        .collect();
    let modified_packages = pb
        .iter()
        .filter_map(|p| {
            let old = ia.get(&p.key())?;
            (old.version != p.version).then(|| ModifiedPackage {
                name: p.name.clone(),
                old_version: old.version.clone(),
                new_version: p.version.clone(),
                manager: p.manager.clone(),
            })
        })
        .collect();
    let ga: HashMap<_, _> = fa.iter().map(|f| (f.path.as_str(), f)).collect();
    let gb: HashMap<_, _> = fb.iter().map(|f| (f.path.as_str(), f)).collect();
    let entry = |f: &FileRecord, id: &str| FileEntry {
        path: f.path.clone(),
        size: f.size,
        modified: f.modified,
        kind: "file".into(),
        snapshot_id: id.into(),
        hash: f.hash.clone(),
    };
    let added_files = fb
        .iter()
        .filter(|f| !ga.contains_key(f.path.as_str()))
        .map(|f| entry(f, idb))
        .collect();
    let removed_files = fa
        .iter()
        .filter(|f| !gb.contains_key(f.path.as_str()))
        .map(|f| entry(f, ida))
        .collect();
    let modified_files = fb
        .iter()
        .filter_map(|f| {
            let old = ga.get(f.path.as_str())?;
            (old.hash != f.hash).then(|| ModifiedFile {
                path: f.path.clone(),
                old_size: old.size,
                new_size: f.size,
                old_modified: old.modified,
                new_modified: f.modified,
            })
        })
        .collect();
    // snapshot_a/b are filled in by the caller.
    let placeholder = Snapshot {
        id: String::new(),
        timestamp: Utc::now(),
        message: None,
        machine_id: String::new(),
        machine_name: String::new(),
        size: 0,
        file_count: 0,
        package_count: 0,
        status: String::new(),
        sync_status: String::new(),
        git_commit: None,
        tags: vec![],
        packages_by_manager: BTreeMap::new(),
        top_changed_files: vec![],
        diff_summary: None,
    };
    SnapshotComparison {
        snapshot_a: placeholder.clone(),
        snapshot_b: placeholder,
        added_packages,
        removed_packages,
        modified_packages,
        added_files,
        removed_files,
        modified_files,
    }
}

pub fn build_tree(files: &[FileRecord], snapshot_id: &str) -> Vec<FileTreeNode> {
    #[derive(Default)]
    struct Dir {
        dirs: BTreeMap<String, Dir>,
        files: Vec<FileRecord>,
    }
    fn to_nodes(dir: &Dir, prefix: &str, sid: &str) -> (Vec<FileTreeNode>, usize) {
        let mut out = Vec::new();
        let mut total = 0;
        for (name, sub) in &dir.dirs {
            let path = format!("{prefix}/{name}");
            let (children, count) = to_nodes(sub, &path, sid);
            total += count;
            out.push(FileTreeNode {
                name: name.clone(),
                path,
                kind: "directory".into(),
                size: None,
                modified: None,
                children: Some(children),
                file_count: Some(count),
                snapshot_id: sid.into(),
            });
        }
        for f in &dir.files {
            total += 1;
            let name = f.path.rsplit('/').next().unwrap_or(&f.path).to_string();
            out.push(FileTreeNode {
                name,
                path: f.path.clone(),
                kind: "file".into(),
                size: Some(f.size),
                modified: Some(f.modified),
                children: None,
                file_count: None,
                snapshot_id: sid.into(),
            });
        }
        (out, total)
    }
    let mut root = Dir::default();
    let mut desktop = Vec::new();
    for f in files {
        if f.path == "dconf:/" {
            desktop.push(f.clone());
            continue;
        }
        let rest = f.path.trim_start_matches("~/");
        let parts: Vec<&str> = rest.split('/').collect();
        let mut cur = &mut root;
        for p in &parts[..parts.len() - 1] {
            cur = cur.dirs.entry(p.to_string()).or_default();
        }
        cur.files.push(f.clone());
    }
    let (children, count) = to_nodes(&root, "~", snapshot_id);
    let mut out = vec![FileTreeNode {
        name: "~".into(),
        path: "~".into(),
        kind: "directory".into(),
        size: None,
        modified: None,
        children: Some(children),
        file_count: Some(count),
        snapshot_id: snapshot_id.into(),
    }];
    for d in desktop {
        out.push(FileTreeNode {
            name: "Desktop settings (dconf)".into(),
            path: d.path.clone(),
            kind: "file".into(),
            size: Some(d.size),
            modified: Some(d.modified),
            children: None,
            file_count: None,
            snapshot_id: snapshot_id.into(),
        });
    }
    out
}

fn mime_for(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("");
    match ext {
        "json" => "application/json",
        "toml" => "application/toml",
        "yaml" | "yml" => "application/yaml",
        "lua" => "text/x-lua",
        "vim" => "text/x-vim",
        "sh" | "bash" | "zsh" | "bashrc" | "zshrc" | "profile" => "text/x-shellscript",
        "fish" => "text/x-fish",
        "ini" | "conf" => "text/plain",
        _ if path == "dconf:/" => "text/x-ini",
        _ if path.ends_with("rc") || path.ends_with("profile") || path.ends_with("aliases") => {
            "text/x-shellscript"
        }
        _ => "text/plain",
    }
}

fn to_content(path: &str, bytes: &[u8], modified: DateTime<Utc>) -> FileContent {
    let is_binary = capture::looks_binary(bytes);
    FileContent {
        path: path.into(),
        content: if is_binary {
            String::new()
        } else {
            String::from_utf8_lossy(bytes).into_owned()
        },
        size: bytes.len() as u64,
        hash: crate::store::sha256_hex(bytes),
        mime_type: if is_binary {
            "application/octet-stream".into()
        } else {
            mime_for(path).into()
        },
        is_binary,
        last_modified: modified,
        encoding: if is_binary {
            "binary".into()
        } else {
            "utf-8".into()
        },
    }
}

fn package_links(manager: &str, name: &str) -> ExternalLinks {
    let site = match manager {
        "apt" => format!("https://packages.ubuntu.com/search?keywords={name}"),
        "snap" => format!("https://snapcraft.io/{name}"),
        "flatpak" => format!("https://flathub.org/apps/{name}"),
        "pip" => format!("https://pypi.org/project/{name}/"),
        "npm" => format!("https://www.npmjs.com/package/{name}"),
        "cargo" => format!("https://crates.io/crates/{name}"),
        "brew" => format!("https://formulae.brew.sh/formula/{name}"),
        _ => return ExternalLinks::default(),
    };
    ExternalLinks {
        package_site: Some(site),
        ..Default::default()
    }
}

/// Only names made of these characters go into the generated script.
fn safe_token(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._+:@/-=~".contains(&b))
}

pub fn install_script(snapshot: &Snapshot, missing: &[Package], dconf: Option<&str>) -> String {
    let mut by: BTreeMap<&str, Vec<&Package>> = BTreeMap::new();
    let mut skipped = Vec::new();
    for p in missing {
        if safe_token(&p.name) && (p.version.is_empty() || safe_token(&p.version)) {
            by.entry(p.manager.as_str()).or_default().push(p);
        } else {
            skipped.push(
                format!("{}:{}", p.manager, p.name)
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || "._+:@/-".contains(c) {
                            c
                        } else {
                            '?'
                        }
                    })
                    .collect::<String>(),
            );
        }
    }
    let mut s = String::new();
    s.push_str("#!/usr/bin/env bash\n");
    s.push_str(&format!(
        "# UDS restore script for snapshot {} ({}) from {}\n# Installs the packages that are missing on this machine. Review it before running.\nset -u\nhave() {{ command -v \"$1\" >/dev/null 2>&1; }}\nfailed=0\n",
        snapshot.id,
        snapshot.timestamp.format("%Y-%m-%d %H:%M UTC"),
        snapshot.machine_name.replace(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '.', "_")
    ));
    if by.is_empty() && dconf.is_none() {
        s.push_str("echo 'Nothing to install: every package from the snapshot is already here.'\n");
    }
    for (manager, pkgs) in &by {
        let names = |with_version: bool, sep: &str| {
            pkgs.iter()
                .map(|p| {
                    if with_version && !p.version.is_empty() {
                        format!("{}{sep}{}", p.name, p.version)
                    } else {
                        p.name.clone()
                    }
                })
                .collect::<Vec<_>>()
        };
        s.push_str(&format!("\n# {manager}: {} package(s)\n", pkgs.len()));
        match *manager {
            "apt" => {
                s.push_str(&format!(
                    "if have apt-get; then\n  sudo apt-get update && sudo apt-get install -y {} || failed=1\nelse echo 'apt-get not found, skipping apt packages'; fi\n",
                    names(false, "").join(" ")
                ));
            }
            "snap" => {
                s.push_str("if have snap; then\n");
                for p in pkgs {
                    let classic = p.remote.as_deref() == Some("classic");
                    let ch = p
                        .channel
                        .as_deref()
                        .filter(|c| safe_token(c))
                        .map(|c| format!(" --channel={c}"))
                        .unwrap_or_default();
                    s.push_str(&format!(
                        "  sudo snap install {}{}{} || failed=1\n",
                        p.name,
                        ch,
                        if classic { " --classic" } else { "" }
                    ));
                }
                s.push_str("else echo 'snap not found, skipping snaps'; fi\n");
            }
            "flatpak" => {
                s.push_str("if have flatpak; then\n");
                for p in pkgs {
                    let remote = p
                        .remote
                        .as_deref()
                        .filter(|r| safe_token(r))
                        .unwrap_or("flathub");
                    s.push_str(&format!(
                        "  flatpak install -y {remote} {} || failed=1\n",
                        p.name
                    ));
                }
                s.push_str("else echo 'flatpak not found, skipping flatpaks'; fi\n");
            }
            "pip" => s.push_str(&format!(
                "if have python3; then\n  python3 -m pip install --user {} || failed=1\nfi\n",
                names(true, "==").join(" ")
            )),
            "npm" => s.push_str(&format!(
                "if have npm; then\n  npm install -g {} || failed=1\nfi\n",
                names(true, "@").join(" ")
            )),
            "cargo" => s.push_str(&format!(
                "if have cargo; then\n  cargo install {} || failed=1\nfi\n",
                names(false, "").join(" ")
            )),
            "brew" => s.push_str(&format!(
                "if have brew; then\n  brew install {} || failed=1\nfi\n",
                names(false, "").join(" ")
            )),
            other => s.push_str(&format!(
                "echo 'No installer for {other}; install manually: {}'\n",
                names(true, " ").join(", ")
            )),
        }
    }
    if let Some(d) = dconf {
        // Quoted heredoc: the dump is written verbatim, nothing inside is executed.
        s.push_str("\n# Desktop settings (GNOME / dconf)\nif have dconf; then\n  dconf load / <<'UDS_DCONF_EOF'\n");
        s.push_str(&d.replace("\nUDS_DCONF_EOF", "\nUDS_DCONF_EOF_"));
        if !d.ends_with('\n') {
            s.push('\n');
        }
        s.push_str("UDS_DCONF_EOF\nfi\n");
    }
    if !skipped.is_empty() {
        s.push_str(&format!(
            "\necho 'Skipped (unusual names, install by hand): {}'\n",
            skipped.join(" ")
        ));
    }
    s.push_str("\nif [ \"$failed\" = 0 ]; then echo 'UDS restore: done'; else echo 'UDS restore: some installs failed, see above'; exit 1; fi\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(m: &str, n: &str, v: &str) -> Package {
        Package {
            name: n.into(),
            version: v.into(),
            manager: m.into(),
            installed_at: Utc::now(),
            snapshot_id: String::new(),
            description: None,
            size: None,
            installation_type: "manual".into(),
            architecture: None,
            remote: None,
            channel: None,
        }
    }

    #[test]
    fn script_refuses_injection_and_groups_by_manager() {
        let snap = diff_parts(&[], &[], &[], &[], "", "").snapshot_a;
        let missing = vec![
            p("apt", "git", "1"),
            p("apt", "curl", "8"),
            p("npm", "typescript", "5.6.3"),
            p("apt", "x; rm -rf ~", "1"),
            p("snap", "code", "1"),
        ];
        let s = install_script(&snap, &missing, Some("[org/gnome]\nx=1\n"));
        assert!(s.contains("sudo apt-get install -y git curl"));
        assert!(s.contains("npm install -g typescript@5.6.3"));
        assert!(!s.contains("rm -rf"));
        assert!(s.contains("dconf load / <<'UDS_DCONF_EOF'"));
    }

    #[test]
    fn tree_groups_directories() {
        let f = |path: &str| FileRecord {
            path: path.into(),
            hash: "0".repeat(64),
            size: 1,
            mode: 0o644,
            modified: Utc::now(),
            is_binary: false,
        };
        let t = build_tree(
            &[
                f("~/.bashrc"),
                f("~/.config/nvim/init.lua"),
                f("~/.config/nvim/lua/x.lua"),
                f("dconf:/"),
            ],
            "s",
        );
        assert_eq!(t[0].file_count, Some(3));
        assert_eq!(t.len(), 2);
        let cfg = t[0]
            .children
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.name == ".config")
            .unwrap();
        assert_eq!(cfg.file_count, Some(2));
    }
}
