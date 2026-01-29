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
  arch: string
  last_seen: string
  snapshot_count: number
}

export interface Package {
  name: string
  version: string
  manager: 'npm' | 'pip' | 'cargo' | 'brew' | 'apt' | 'yum' | 'pacman'
  installed_at: string
  snapshot_id: string
}

export interface FileEntry {
  path: string
  size: number
  modified: string
  type: 'file' | 'directory'
  snapshot_id: string
}

export interface VaultEntry {
  id: string
  name: string
  type: 'password' | 'key' | 'certificate' | 'note'
  created_at: string
  updated_at: string
  snapshot_id: string
}

export interface WebSocketEvent {
  type: 'snapshot_started' | 'snapshot_completed' | 'snapshot_failed' | 'sync_started' | 'sync_completed' | 'sync_failed' | 'sync_progress'
  data: any
  timestamp: string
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