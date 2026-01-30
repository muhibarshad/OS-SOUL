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