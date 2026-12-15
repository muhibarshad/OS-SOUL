//! On-disk storage: content-addressed blobs, snapshot manifests per machine,
//! machine records and the local activity log.

use crate::config::{safe_relative, set_private, write_atomic, Paths};
use crate::model::{ActivityEvent, Machine, Manifest, OsInfo};
use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Store {
    pub paths: Paths,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineIdentity {
    pub machine_id: String,
    pub created_at: DateTime<Utc>,
}

/// The record each machine publishes into the shared repo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineRecord {
    pub id: String,
    pub hostname: String,
    pub os: OsInfo,
    pub last_seen: DateTime<Utc>,
    pub last_sync: Option<DateTime<Utc>>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn valid_hash(h: &str) -> bool {
    h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() < 100
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

impl Store {
    pub fn new(paths: Paths) -> Result<Self> {
        paths.ensure()?;
        Ok(Self { paths })
    }

    // ------------------------------------------------------------ objects

    fn object_path(&self, hash: &str) -> Result<PathBuf> {
        if !valid_hash(hash) {
            bail!("bad object hash");
        }
        Ok(self.paths.objects().join(&hash[..2]).join(&hash[2..]))
    }

    pub fn put_object(&self, bytes: &[u8]) -> Result<String> {
        let hash = sha256_hex(bytes);
        let path = self.object_path(&hash)?;
        if !path.exists() {
            write_atomic(&path, bytes)?;
        }
        Ok(hash)
    }

    pub fn get_object(&self, hash: &str) -> Result<Vec<u8>> {
        let path = self.object_path(hash)?;
        let bytes = std::fs::read(&path)
            .with_context(|| format!("object {hash} missing (run uds sync?)"))?;
        if sha256_hex(&bytes) != hash {
            bail!("object {hash} is corrupt");
        }
        Ok(bytes)
    }

    pub fn has_object(&self, hash: &str) -> bool {
        self.object_path(hash).map(|p| p.exists()).unwrap_or(false)
    }

    // ------------------------------------------------------------ identity

    pub fn identity(&self) -> Result<MachineIdentity> {
        let file = self.paths.data.join("machine.json");
        if let Ok(raw) = std::fs::read_to_string(&file) {
            if let Ok(id) = serde_json::from_str::<MachineIdentity>(&raw) {
                if valid_id(&id.machine_id) {
                    return Ok(id);
                }
            }
        }
        let id = MachineIdentity {
            machine_id: format!("m_{}", &uuid::Uuid::new_v4().simple().to_string()[..12]),
            created_at: Utc::now(),
        };
        write_atomic(&file, serde_json::to_string_pretty(&id)?.as_bytes())?;
        Ok(id)
    }

    pub fn write_machine_record(&self, rec: &MachineRecord) -> Result<()> {
        let file = self.paths.machine_dir(&rec.id).join("machine.json");
        write_atomic(&file, serde_json::to_string_pretty(rec)?.as_bytes())
    }

    pub fn machine_records(&self) -> Vec<MachineRecord> {
        let mut out = Vec::new();
        let Ok(rd) = std::fs::read_dir(self.paths.machines()) else {
            return out;
        };
        for e in rd.flatten() {
            let f = e.path().join("machine.json");
            if let Ok(raw) = std::fs::read_to_string(&f) {
                if let Ok(rec) = serde_json::from_str::<MachineRecord>(&raw) {
                    if valid_id(&rec.id) {
                        out.push(rec);
                    }
                }
            }
        }
        out
    }

    // ------------------------------------------------------------ manifests

    pub fn save_manifest(&self, m: &Manifest) -> Result<()> {
        if !valid_id(&m.snapshot.id) || !valid_id(&m.snapshot.machine_id) {
            bail!("bad snapshot id");
        }
        let file = self
            .paths
            .snapshots_dir(&m.snapshot.machine_id)
            .join(format!("{}.json", m.snapshot.id));
        write_atomic(&file, serde_json::to_string(m)?.as_bytes())
    }

    /// Every manifest of one machine (or all machines), newest first.
    /// Manifests that come from other machines are validated before use.
    pub fn manifests(&self, machine: Option<&str>) -> Vec<Manifest> {
        let mut out = Vec::new();
        let dirs: Vec<PathBuf> = match machine {
            Some(m) if valid_id(m) => vec![self.paths.snapshots_dir(m)],
            Some(_) => vec![],
            None => std::fs::read_dir(self.paths.machines())
                .map(|rd| rd.flatten().map(|e| e.path().join("snapshots")).collect())
                .unwrap_or_default(),
        };
        for dir in dirs {
            let Ok(rd) = std::fs::read_dir(&dir) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) != Some("json") {
                    continue;
                }
                let Ok(raw) = std::fs::read_to_string(&p) else {
                    continue;
                };
                match serde_json::from_str::<Manifest>(&raw) {
                    Ok(m) if manifest_is_safe(&m) => out.push(m),
                    Ok(_) => tracing::warn!("ignoring unsafe manifest {}", p.display()),
                    Err(e) => tracing::warn!("ignoring unreadable manifest {}: {e}", p.display()),
                }
            }
        }
        out.sort_by(|a, b| b.snapshot.timestamp.cmp(&a.snapshot.timestamp));
        out
    }

    pub fn manifest(&self, id: &str) -> Result<Manifest> {
        if !valid_id(id) {
            bail!("snapshot not found: {id}");
        }
        self.manifests(None)
            .into_iter()
            .find(|m| m.snapshot.id == id)
            .with_context(|| format!("snapshot not found: {id}"))
    }

    pub fn delete_manifest(&self, id: &str) -> Result<()> {
        let m = self.manifest(id)?;
        let file = self
            .paths
            .snapshots_dir(&m.snapshot.machine_id)
            .join(format!("{id}.json"));
        std::fs::remove_file(file)?;
        Ok(())
    }

    /// Bytes used by the shared repo (objects + manifests).
    pub fn storage_used(&self) -> u64 {
        walkdir::WalkDir::new(&self.paths.repo)
            .into_iter()
            .flatten()
            .filter(|e| {
                e.file_type().is_file() && !e.path().components().any(|c| c.as_os_str() == ".git")
            })
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum()
    }

    // ------------------------------------------------------------ activity

    pub fn log_activity(&self, ev: &ActivityEvent) -> Result<()> {
        let file = self.paths.data.join("activity.jsonl");
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)?;
        writeln!(f, "{}", serde_json::to_string(ev)?)?;
        set_private(&file);
        Ok(())
    }

    pub fn activity(&self, limit: usize) -> Vec<ActivityEvent> {
        let raw =
            std::fs::read_to_string(self.paths.data.join("activity.jsonl")).unwrap_or_default();
        let mut v: Vec<ActivityEvent> = raw
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        v.reverse();
        v.truncate(limit);
        v
    }
}

pub fn manifest_is_safe(m: &Manifest) -> bool {
    valid_id(&m.snapshot.id)
        && valid_id(&m.snapshot.machine_id)
        && m.files
            .iter()
            .all(|f| (f.path == "dconf:/" || safe_relative(&f.path).is_ok()) && valid_hash(&f.hash))
}

impl MachineRecord {
    pub fn to_machine(&self, snapshots: &[Manifest], current_id: &str) -> Machine {
        let mine: Vec<&Manifest> = snapshots
            .iter()
            .filter(|m| m.snapshot.machine_id == self.id)
            .collect();
        Machine {
            id: self.id.clone(),
            hostname: self.hostname.clone(),
            os: self.os.os.clone(),
            os_version: self.os.os_version.clone(),
            kernel_version: self.os.kernel_version.clone(),
            arch: self.os.arch.clone(),
            last_seen: self.last_seen,
            last_sync: self.last_sync,
            snapshot_count: mine.len(),
            package_count: mine.first().map(|m| m.packages.len()),
            sync_status: Some(
                if self.last_sync.is_some() {
                    "completed"
                } else {
                    "idle"
                }
                .to_string(),
            ),
            is_current: self.id == current_id,
        }
    }
}
