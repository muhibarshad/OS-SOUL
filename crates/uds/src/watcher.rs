//! Real-time change detection.
//!
//! * Tracked dotfiles are watched with inotify (via `notify`). Every change is
//!   pushed to the dashboard as a `file_changed` event at once. When the
//!   files go quiet for a while (default 30 s) and `sync_on_config_change` is
//!   on, a snapshot is taken automatically, and synced if auto sync is on.
//! * Package databases (dpkg, snap, flatpak) are polled for changes; an
//!   install or removal emits `packages_changed` and, with
//!   `sync_on_package_install`, an automatic snapshot.
//! * The auto-snapshot frequency from settings runs on a timer.
//!
//! Settings changes restart the watcher so new tracked paths apply at once.

use crate::capture::FileFilter;
use crate::engine::SharedEngine;
use notify::{EventKind, RecursiveMode, Watcher};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::mpsc;

fn env_secs(name: &str, default: u64) -> Duration {
    Duration::from_secs(
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default),
    )
}

/// Files whose modification time tells us a package manager changed something.
fn package_sources(engine: &SharedEngine) -> Vec<(String, PathBuf)> {
    let mut v = vec![
        ("apt".to_string(), PathBuf::from("/var/lib/dpkg/status")),
        (
            "snap".to_string(),
            PathBuf::from("/var/lib/snapd/state.json"),
        ),
        ("flatpak".to_string(), PathBuf::from("/var/lib/flatpak/app")),
        (
            "flatpak".to_string(),
            engine.paths.user_home.join(".local/share/flatpak/app"),
        ),
    ];
    if let Ok(f) = std::env::var("UDS_PACKAGES_FROM") {
        v.push(("test".to_string(), PathBuf::from(f)));
    }
    v
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

pub fn spawn(engine: SharedEngine) {
    tokio::spawn(async move {
        let mut version = engine.settings_version.subscribe();
        loop {
            let run = run_once(engine.clone());
            tokio::select! {
                _ = run => {}
                changed = version.changed() => {
                    if changed.is_err() { return; }
                    tracing::info!("settings changed, restarting watcher");
                }
            }
        }
    });
}

async fn auto_snapshot(engine: &SharedEngine, message: String, sync_after: bool) {
    match engine
        .create_snapshot(Some(message), vec!["auto".into()])
        .await
    {
        Ok(s) => {
            tracing::info!(id = %s.id, "automatic snapshot");
            let settings = engine.settings();
            if sync_after
                && settings.sync.auto_sync_enabled
                && !settings.sync.git_remote_url.is_empty()
            {
                if let Err(e) = engine.sync().await {
                    tracing::warn!("automatic sync failed: {e:#}");
                }
            }
        }
        Err(e) => tracing::warn!("automatic snapshot failed: {e:#}"),
    }
}

async fn run_once(engine: SharedEngine) {
    let settings = engine.settings();
    let filter = FileFilter::new(&settings);
    let roots: Vec<PathBuf> = settings
        .tracking
        .tracked_directories
        .iter()
        .filter_map(|t| engine.paths.from_display(t).ok())
        .collect();

    // notify's callback runs on its own thread; hand events to tokio.
    let (tx, mut rx) = mpsc::unbounded_channel::<notify::Event>();
    let mut watcher =
        match notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(ev) = res {
                let _ = tx.send(ev);
            }
        }) {
            Ok(w) => Some(w),
            Err(e) => {
                tracing::warn!("file watching unavailable: {e}");
                None
            }
        };

    // Directories are watched recursively. Single files are watched through
    // their parent directory, so editors that replace the file still count.
    let mut watched_dirs = HashSet::new();
    let mut count = 0;
    if let Some(w) = watcher.as_mut() {
        for root in &roots {
            if root.is_dir() {
                if w.watch(root, RecursiveMode::Recursive).is_ok() {
                    count += 1;
                }
            } else if let Some(parent) = root.parent() {
                if parent.is_dir() && watched_dirs.insert(parent.to_path_buf()) {
                    let _ = w.watch(parent, RecursiveMode::NonRecursive);
                }
                count += 1;
            }
        }
    }
    engine.watching.store(count, Ordering::Relaxed);
    tracing::info!(paths = count, "watching tracked paths");

    let quiet = env_secs("UDS_CHANGE_DEBOUNCE_SECS", 30);
    let poll = env_secs("UDS_PACKAGE_POLL_SECS", 15);
    let interval = settings.auto_snapshot_interval();
    let sources = package_sources(&engine);
    let mut last_mtimes: HashMap<PathBuf, Option<SystemTime>> =
        sources.iter().map(|(_, p)| (p.clone(), mtime(p))).collect();

    let mut pending_files: HashSet<String> = HashSet::new();
    let mut last_change: Option<Instant> = None;
    let mut recent: HashMap<String, Instant> = HashMap::new();
    let mut pkg_tick = tokio::time::interval(poll);
    pkg_tick.tick().await;
    let mut next_interval = interval.map(|d| Instant::now() + d);
    let mut tick = tokio::time::interval(Duration::from_millis(500));

    loop {
        tokio::select! {
            Some(ev) = rx.recv() => {
                let change = match ev.kind {
                    EventKind::Create(_) => "created",
                    EventKind::Modify(notify::event::ModifyKind::Metadata(_)) => continue,
                    EventKind::Modify(_) => "modified",
                    EventKind::Remove(_) => "deleted",
                    _ => continue,
                };
                for p in ev.paths {
                    if !roots.iter().any(|r| p.starts_with(r)) || filter.skip_path(&p) || filter.is_secret(&p) {
                        continue;
                    }
                    if p.is_dir() { continue; }
                    let Some(display) = engine.paths.to_display(&p) else { continue };
                    // Editors fire several events per save; report each path once a second.
                    let now = Instant::now();
                    if recent.get(&display).map(|t| now - *t < Duration::from_secs(1)).unwrap_or(false) {
                        last_change = Some(now);
                        continue;
                    }
                    recent.insert(display.clone(), now);
                    let change = if change == "created" && pending_files.contains(&display) { "modified" } else { change };
                    engine.emit("file_changed", json!({ "path": display, "change_type": change }));
                    pending_files.insert(display);
                    last_change = Some(now);
                }
            }
            _ = pkg_tick.tick() => {
                let mut changed_sources = Vec::new();
                for (name, p) in &sources {
                    let m = mtime(p);
                    if last_mtimes.get(p).copied().flatten() != m {
                        last_mtimes.insert(p.clone(), m);
                        changed_sources.push(name.clone());
                    }
                }
                if !changed_sources.is_empty() {
                    changed_sources.dedup();
                    let source = changed_sources.join(",");
                    engine.emit("packages_changed", json!({ "source": source }));
                    if engine.settings().sync.sync_on_package_install {
                        auto_snapshot(&engine, format!("Auto: packages changed ({source})"), true).await;
                    }
                }
            }
            _ = tick.tick() => {
                if let Some(t) = last_change {
                    if t.elapsed() >= quiet {
                        last_change = None;
                        recent.clear();
                        let files: Vec<String> = pending_files.drain().collect();
                        if engine.settings().sync.sync_on_config_change && !files.is_empty() {
                            let mut shown: Vec<String> = files.iter().take(3).cloned().collect();
                            shown.sort();
                            let more = if files.len() > 3 { format!(" and {} more", files.len() - 3) } else { String::new() };
                            auto_snapshot(&engine, format!("Auto: changed {}{more}", shown.join(", ")), true).await;
                        }
                    }
                }
                if let (Some(at), Some(every)) = (next_interval, interval) {
                    if Instant::now() >= at {
                        next_interval = Some(Instant::now() + every);
                        auto_snapshot(&engine, "Scheduled snapshot".into(), true).await;
                    }
                }
            }
        }
    }
}
