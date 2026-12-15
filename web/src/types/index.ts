// Core API Types
export interface Status {
  version: string
  uptime: number
  last_sync: string | null
  sync_status: 'idle' | 'syncing' | 'error' | 'conflicts'
  total_snapshots: number
  hostname: string
  vault_status: 'locked' | 'unlocked'
  total_files: number
  sync_progress?: number
  machine_id: string
  watching: number
}

export interface Snapshot {
  id: string
  timestamp: string
  message?: string
  machine_id: string
  machine_name: string
  size: number
  file_count: number
  package_count: number
  status: 'completed' | 'failed' | 'in_progress'
  sync_status: 'pending' | 'synced' | 'error'
  git_commit?: string
  tags: string[]
  packages_by_manager: Record<string, number>
  top_changed_files: string[]
  diff_summary?: {
    added_packages: number
    removed_packages: number
    modified_files: number
  }
}

export interface ActivityEvent {
  id: string
  type: 'capture' | 'restore' | 'push' | 'pull' | 'sync'
  timestamp: string
  duration: number
  status: 'completed' | 'failed' | 'in_progress'
  message?: string
  snapshot_id?: string
}

export interface Machine {
  id: string
  hostname: string
  os: string
  os_version?: string
  kernel_version?: string
  arch: string
  last_seen: string
  last_sync?: string
  snapshot_count: number
  package_count?: number
  sync_status?: 'idle' | 'syncing' | 'error' | 'completed'
  ip_address?: string
  is_unique_to_machine?: boolean
  is_current?: boolean
}

export interface Package {
  name: string
  version: string
  manager: 'npm' | 'pip' | 'cargo' | 'brew' | 'apt' | 'yum' | 'pacman' | 'snap' | 'flatpak' | 'gem' | 'go'
  installed_at: string
  snapshot_id: string
  description?: string
  size?: number
  installation_type: 'manual' | 'auto' | 'dependency'
  dependencies?: string[]
  homepage?: string
  license?: string
  is_pinned?: boolean
  channel?: string // for snap
  remote?: string // for flatpak
  ppa?: string // for apt
  architecture?: string
  is_unique_to_machine?: boolean
}

export interface PackageStats {
  total_packages: number
  by_manager: Record<string, number>
  most_common: Array<{
    name: string
    count: number
    managers: string[]
  }>
  growth_over_time: Array<{
    date: string
    count: number
    manager: string
  }>
}

export interface PackageDetail extends Package {
  version_history: Array<{
    version: string
    snapshot_id: string
    timestamp: string
  }>
  reverse_dependencies?: string[]
  external_links: {
    homepage?: string
    repository?: string
    documentation?: string
    package_site?: string
  }
}

export interface FileEntry {
  path: string
  size: number
  modified: string
  type: 'file' | 'directory'
  snapshot_id: string
  content?: string
  hash?: string
  mime_type?: string
  is_binary?: boolean
  git_history?: GitFileHistory[]
}

export interface FileTreeNode {
  name: string
  path: string
  type: 'file' | 'directory'
  size?: number
  modified?: string
  children?: FileTreeNode[]
  file_count?: number
  is_expanded?: boolean
  snapshot_id: string
}

export interface GitFileHistory {
  commit: string
  author: string
  date: string
  message: string
  changes: 'added' | 'modified' | 'deleted'
}

export interface FileContent {
  path: string
  content: string
  size: number
  hash: string
  mime_type: string
  is_binary: boolean
  last_modified: string
  encoding: string
}

export interface FileDiff {
  path: string
  old_content: string
  new_content: string
  diff_lines: DiffLine[]
}

export interface DiffLine {
  line_number_old?: number
  line_number_new?: number
  content: string
  type: 'added' | 'removed' | 'unchanged' | 'modified'
}

export interface VaultEntry {
  id: string
  name: string
  type: 'password' | 'key' | 'certificate' | 'note'
  created_at: string
  updated_at: string
  snapshot_id: string
}

// Dashboard Types
export interface DashboardMetrics {
  total_snapshots: number
  snapshots_today: number
  snapshots_this_week: number
  total_files: number
  total_packages: number
  storage_used: number
  sync_health: number
}

export interface SnapshotComparison {
  snapshot_a: Snapshot
  snapshot_b: Snapshot
  added_packages: Package[]
  removed_packages: Package[]
  modified_packages: Array<{
    name: string
    old_version: string
    new_version: string
    manager: string
  }>
  added_files: FileEntry[]
  removed_files: FileEntry[]
  modified_files: Array<{
    path: string
    old_size: number
    new_size: number
    old_modified: string
    new_modified: string
  }>
}

export interface RestoreOperation {
  id: string
  snapshot_id: string
  status: 'pending' | 'in_progress' | 'completed' | 'failed'
  progress: number
  started_at: string
  completed_at?: string
  error_message?: string
}

export interface ChartData {
  date: string
  snapshots: number
  files: number
  packages: number
  size: number
}

// Settings Types
export interface UdsSettings {
  general: GeneralSettings
  sync: SyncSettings
  tracking: TrackingSettings
  vault: VaultSettings
  advanced: AdvancedSettings
}

export interface GeneralSettings {
  machine_name: string
  default_snapshot_message: string
  auto_snapshot_frequency: 'off' | '30min' | '1hr' | '6hr' | '12hr' | '24hr'
  enable_notifications: boolean
  theme: 'light' | 'dark' | 'auto'
}

export interface SyncSettings {
  git_remote_url: string
  auto_sync_enabled: boolean
  sync_on_package_install: boolean
  sync_on_config_change: boolean
  conflict_resolution: 'remote_wins' | 'local_wins' | 'manual'
  git_credentials: {
    type: 'ssh' | 'https'
    ssh_key_path?: string
    https_token?: string
  }
}

export interface TrackingSettings {
  tracked_directories: string[]
  udsignore_patterns: string
  max_file_size_mb: number
  binary_file_handling: 'include' | 'exclude' | 'ask'
}

export interface VaultSettings {
  status: 'locked' | 'unlocked'
  encryption_method: string
  tracked_secret_locations: string[]
  auto_lock_after_minutes: number
}

export interface AdvancedSettings {
  database_path: string
  log_level: 'error' | 'warn' | 'info' | 'debug'
}

// Vault Types
export interface VaultStatus {
  is_locked: boolean
  last_backup: string | null
  auto_lock_after_minutes: number
  encryption_method: string
}

export interface VaultSecret {
  id: string
  name: string
  category: 'ssh_key' | 'gpg_key' | 'cloud_credential' | 'custom'
  created_at: string
  updated_at: string
  metadata: {
    fingerprint?: string
    key_type?: string
    email?: string
    account_id?: string
    provider?: string
    status?: 'active' | 'needs_refresh' | 'expired'
    file_path?: string
  }
}

export interface VaultAuditLog {
  id: string
  action: 'unlock' | 'lock' | 'view' | 'add' | 'remove' | 'export' | 'backup'
  secret_id?: string
  secret_name?: string
  timestamp: string
  user: string
  ip_address?: string
}

export interface VaultStatusResponse extends VaultStatus {
  initialized: boolean
}

// ---------------------------------------------------------------------------
// Extra shapes from docs/API.md
// ---------------------------------------------------------------------------

export interface ApiEnvelope<T> {
  success: boolean
  data: T | null
  error: string | null
  timestamp?: string
}

export interface HealthInfo {
  status: string
  version: string
  hostname: string
  machine_id: string
}

export interface RestoreRequest {
  snapshot_id: string
  restore_files?: boolean
  restore_packages?: boolean
  dry_run?: boolean
  create_backups?: boolean
}

export interface RestorePlanFile {
  path: string
  action: 'create' | 'update' | 'unchanged'
  size: number
}

export interface RestorePlanPackage {
  manager: string
  name: string
  version: string
}

export interface RestorePlan extends RestoreOperation {
  dry_run: boolean
  files: RestorePlanFile[]
  packages: RestorePlanPackage[]
  script: string
  backup_dir: string | null
}

export interface FilesRestoreRequest {
  snapshot_id: string
  paths: string[]
  create_backups?: boolean
}

export interface FilesRestoreResult {
  restored: string[]
  backup_dir: string | null
}

export interface MachineComparison {
  machine_a: Machine
  machine_b: Machine
  only_in_a: Package[]
  only_in_b: Package[]
  version_differences: Array<{ name: string; manager: string; version_a: string; version_b: string }>
  common_count: number
}

export interface SyncStatus {
  configured: boolean
  remote_url: string
  last_sync: string | null
  state: 'idle' | 'syncing' | 'error'
  last_error: string | null
  ahead: number
  behind: number
}

export interface SyncResult {
  pushed: boolean
  pulled: boolean
  commit: string | null
  machines: number
  message: string
}

export interface SyncTestResult {
  ok: boolean
  message: string
}

export type ChartRange = '7d' | '30d' | '90d'

export type DeepPartial<T> = {
  [K in keyof T]?: T[K] extends object ? DeepPartial<T[K]> : T[K]
}

// ---------------------------------------------------------------------------
// WebSocket messages (`/ws?token=`)
// ---------------------------------------------------------------------------

export interface WsEventMap {
  connection_status: { connected: boolean; machine_id: string; hostname: string }
  snapshot_started: Record<string, unknown>
  snapshot_progress: { progress: number; stage: string }
  snapshot_completed: { snapshot: Snapshot }
  snapshot_failed: { error: string }
  sync_started: Record<string, unknown>
  sync_progress: { progress: number; stage: string }
  sync_completed: { result: SyncResult }
  sync_failed: { error: string }
  restore_started: { operation_id: string; snapshot_id: string }
  restore_progress: { progress: number; stage: string }
  restore_completed: { plan: RestorePlan }
  restore_failed: { error: string }
  file_changed: { path: string; change_type: 'created' | 'modified' | 'deleted' }
  packages_changed: { source: string }
  system_status: { status: Status }
}

export type WsMessageType = keyof WsEventMap

export type WsMessage = {
  [K in WsMessageType]: { type: K; data: WsEventMap[K]; timestamp: string }
}[WsMessageType]
