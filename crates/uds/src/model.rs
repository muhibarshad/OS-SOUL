//! Data types. Field names match `web/src/types/index.ts` exactly, so the
//! dashboard and the daemon share one contract (see docs/API.md).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MANIFEST_FORMAT: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DiffSummary {
    pub added_packages: usize,
    pub removed_packages: usize,
    pub modified_files: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub message: Option<String>,
    pub machine_id: String,
    pub machine_name: String,
    /// Total bytes of the captured files.
    pub size: u64,
    pub file_count: usize,
    pub package_count: usize,
    pub status: String,
    pub sync_status: String,
    pub git_commit: Option<String>,
    pub tags: Vec<String>,
    pub packages_by_manager: BTreeMap<String, usize>,
    pub top_changed_files: Vec<String>,
    pub diff_summary: Option<DiffSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub manager: String,
    #[serde(default = "Utc::now")]
    pub installed_at: DateTime<Utc>,
    #[serde(default)]
    pub snapshot_id: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub size: Option<u64>,
    #[serde(default = "manual")]
    pub installation_type: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub architecture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub remote: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub channel: Option<String>,
}

fn manual() -> String {
    "manual".into()
}

impl Package {
    pub fn key(&self) -> (String, String) {
        (self.manager.clone(), self.name.clone())
    }
}

/// One captured file. `path` is `~/relative/path` (so it restores on a machine
/// with another user name) or `dconf:/` for the GNOME settings dump.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileRecord {
    pub path: String,
    pub hash: String,
    pub size: u64,
    pub mode: u32,
    pub modified: DateTime<Utc>,
    pub is_binary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OsInfo {
    pub os: String,
    pub os_version: Option<String>,
    pub kernel_version: Option<String>,
    pub arch: String,
}

/// What is written to `repo/machines/<machine_id>/snapshots/<id>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub snapshot: Snapshot,
    pub os: OsInfo,
    pub packages: Vec<Package>,
    pub files: Vec<FileRecord>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Machine {
    pub id: String,
    pub hostname: String,
    pub os: String,
    pub os_version: Option<String>,
    pub kernel_version: Option<String>,
    pub arch: String,
    pub last_seen: DateTime<Utc>,
    pub last_sync: Option<DateTime<Utc>>,
    pub snapshot_count: usize,
    pub package_count: Option<usize>,
    pub sync_status: Option<String>,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEvent {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub timestamp: DateTime<Utc>,
    /// Seconds.
    pub duration: f64,
    pub status: String,
    pub message: Option<String>,
    pub snapshot_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    pub version: String,
    pub uptime: u64,
    pub last_sync: Option<DateTime<Utc>>,
    pub sync_status: String,
    pub total_snapshots: usize,
    pub hostname: String,
    pub machine_id: String,
    pub vault_status: String,
    pub total_files: usize,
    pub sync_progress: Option<u8>,
    pub watching: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardMetrics {
    pub total_snapshots: usize,
    pub snapshots_today: usize,
    pub snapshots_this_week: usize,
    pub total_files: usize,
    pub total_packages: usize,
    pub storage_used: u64,
    pub sync_health: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartData {
    pub date: String,
    pub snapshots: usize,
    pub files: usize,
    pub packages: usize,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTreeNode {
    pub name: String,
    pub path: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<FileTreeNode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_count: Option<usize>,
    pub snapshot_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub size: u64,
    pub hash: String,
    pub mime_type: String,
    pub is_binary: bool,
    pub last_modified: DateTime<Utc>,
    pub encoding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHistoryEntry {
    pub commit: String,
    pub author: String,
    pub date: DateTime<Utc>,
    pub message: String,
    pub changes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub modified: DateTime<Utc>,
    #[serde(rename = "type")]
    pub kind: String,
    pub snapshot_id: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModifiedPackage {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
    pub manager: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModifiedFile {
    pub path: String,
    pub old_size: u64,
    pub new_size: u64,
    pub old_modified: DateTime<Utc>,
    pub new_modified: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotComparison {
    pub snapshot_a: Snapshot,
    pub snapshot_b: Snapshot,
    pub added_packages: Vec<Package>,
    pub removed_packages: Vec<Package>,
    pub modified_packages: Vec<ModifiedPackage>,
    pub added_files: Vec<FileEntry>,
    pub removed_files: Vec<FileEntry>,
    pub modified_files: Vec<ModifiedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedFile {
    pub path: String,
    pub action: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedPackage {
    pub manager: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestorePlan {
    pub id: String,
    pub snapshot_id: String,
    pub status: String,
    pub progress: u8,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub dry_run: bool,
    pub files: Vec<PlannedFile>,
    pub packages: Vec<PlannedPackage>,
    pub script: String,
    pub backup_dir: Option<String>,
    #[serde(default)]
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionHistoryEntry {
    pub version: String,
    pub snapshot_id: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExternalLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_site: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDetail {
    #[serde(flatten)]
    pub package: Package,
    pub version_history: Vec<VersionHistoryEntry>,
    pub reverse_dependencies: Vec<String>,
    pub external_links: ExternalLinks,
    pub machines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MostCommon {
    pub name: String,
    pub count: usize,
    pub managers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Growth {
    pub date: String,
    pub count: usize,
    pub manager: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageStats {
    pub total_packages: usize,
    pub by_manager: BTreeMap<String, usize>,
    pub most_common: Vec<MostCommon>,
    pub growth_over_time: Vec<Growth>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDifference {
    pub name: String,
    pub manager: String,
    pub version_a: String,
    pub version_b: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineComparison {
    pub machine_a: Machine,
    pub machine_b: Machine,
    pub only_in_a: Vec<Package>,
    pub only_in_b: Vec<Package>,
    pub version_differences: Vec<VersionDifference>,
    pub common_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncStatus {
    pub configured: bool,
    pub remote_url: String,
    pub last_sync: Option<DateTime<Utc>>,
    pub state: String,
    pub last_error: Option<String>,
    pub ahead: u32,
    pub behind: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub pushed: bool,
    pub pulled: bool,
    pub commit: Option<String>,
    pub machines: usize,
    pub message: String,
}
