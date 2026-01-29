-- Initial database schema for UDS
-- Migration: 001_initial_schema

-- Machines table - stores information about different machines
CREATE TABLE IF NOT EXISTS machines (
    machine_id TEXT PRIMARY KEY,
    hostname TEXT NOT NULL,
    first_seen TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_sync TIMESTAMP,
    ubuntu_version TEXT,
    kernel_version TEXT,
    architecture TEXT,
    cpu_cores INTEGER,
    memory_mb INTEGER,
    disk_gb INTEGER,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Snapshots table - stores system snapshots
CREATE TABLE IF NOT EXISTS snapshots (
    id TEXT PRIMARY KEY,
    machine_id TEXT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    ubuntu_version TEXT,
    kernel_version TEXT,
    total_packages INTEGER DEFAULT 0,
    snapshot_size_bytes INTEGER DEFAULT 0,
    git_commit_hash TEXT,
    tags TEXT, -- JSON array of tags
    description TEXT,
    is_encrypted BOOLEAN DEFAULT FALSE,
    compression_type TEXT DEFAULT 'none',
    FOREIGN KEY(machine_id) REFERENCES machines(machine_id) ON DELETE CASCADE
);

-- Tracked files table - stores information about tracked files
CREATE TABLE IF NOT EXISTS tracked_files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    snapshot_id TEXT NOT NULL,
    file_path TEXT NOT NULL,
    file_type TEXT NOT NULL, -- 'file', 'directory', 'symlink'
    sha256_hash TEXT,
    size_bytes INTEGER,
    last_modified TIMESTAMP,
    permissions TEXT, -- octal string
    is_symlink BOOLEAN DEFAULT FALSE,
    symlink_target TEXT,
    is_binary BOOLEAN DEFAULT FALSE,
    mime_type TEXT,
    is_encrypted BOOLEAN DEFAULT FALSE,
    priority INTEGER DEFAULT 0,
    tags TEXT, -- JSON array of tags
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY(snapshot_id) REFERENCES snapshots(id) ON DELETE CASCADE
);

-- Packages table - stores package information
CREATE TABLE IF NOT EXISTS packages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    snapshot_id TEXT NOT NULL,
    package_name TEXT NOT NULL,
    package_manager TEXT NOT NULL, -- 'apt', 'snap', 'flatpak', 'pip', etc.
    version TEXT,
    architecture TEXT,
    is_manual BOOLEAN DEFAULT FALSE,
    is_auto_installed BOOLEAN DEFAULT FALSE,
    size_bytes INTEGER,
    description TEXT,
    maintainer TEXT,
    homepage TEXT,
    dependencies TEXT, -- JSON array of dependencies
    provides TEXT, -- JSON array of provided virtual packages
    category TEXT,
    source TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY(snapshot_id) REFERENCES snapshots(id) ON DELETE CASCADE
);

-- Sync log table - logs synchronization actions
CREATE TABLE IF NOT EXISTS sync_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    machine_id TEXT,
    snapshot_id TEXT,
    timestamp TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    action TEXT NOT NULL, -- 'create_snapshot', 'sync', 'restore', etc.
    status TEXT NOT NULL, -- 'started', 'completed', 'failed', 'cancelled'
    details TEXT, -- JSON object with additional details
    duration_ms INTEGER,
    error_message TEXT,
    files_processed INTEGER DEFAULT 0,
    bytes_transferred INTEGER DEFAULT 0,
    FOREIGN KEY(machine_id) REFERENCES machines(machine_id) ON DELETE SET NULL,
    FOREIGN KEY(snapshot_id) REFERENCES snapshots(id) ON DELETE SET NULL
);

-- Create indexes for better performance
CREATE INDEX IF NOT EXISTS idx_snapshots_machine_id ON snapshots(machine_id);
CREATE INDEX IF NOT EXISTS idx_snapshots_created_at ON snapshots(created_at);
CREATE INDEX IF NOT EXISTS idx_snapshots_machine_created ON snapshots(machine_id, created_at);

CREATE INDEX IF NOT EXISTS idx_tracked_files_snapshot_id ON tracked_files(snapshot_id);
CREATE INDEX IF NOT EXISTS idx_tracked_files_file_path ON tracked_files(file_path);
CREATE INDEX IF NOT EXISTS idx_tracked_files_sha256_hash ON tracked_files(sha256_hash);
CREATE INDEX IF NOT EXISTS idx_tracked_files_file_type ON tracked_files(file_type);

CREATE INDEX IF NOT EXISTS idx_packages_snapshot_id ON packages(snapshot_id);
CREATE INDEX IF NOT EXISTS idx_packages_package_name ON packages(package_name);
CREATE INDEX IF NOT EXISTS idx_packages_package_manager ON packages(package_manager);
CREATE INDEX IF NOT EXISTS idx_packages_snapshot_manager ON packages(snapshot_id, package_manager);

CREATE INDEX IF NOT EXISTS idx_sync_log_machine_id ON sync_log(machine_id);
CREATE INDEX IF NOT EXISTS idx_sync_log_snapshot_id ON sync_log(snapshot_id);
CREATE INDEX IF NOT EXISTS idx_sync_log_timestamp ON sync_log(timestamp);
CREATE INDEX IF NOT EXISTS idx_sync_log_action ON sync_log(action);
CREATE INDEX IF NOT EXISTS idx_sync_log_status ON sync_log(status);

CREATE INDEX IF NOT EXISTS idx_machines_hostname ON machines(hostname);
CREATE INDEX IF NOT EXISTS idx_machines_first_seen ON machines(first_seen);
CREATE INDEX IF NOT EXISTS idx_machines_last_sync ON machines(last_sync);

-- Trigger to update updated_at timestamp for machines
CREATE TRIGGER IF NOT EXISTS update_machines_updated_at
    AFTER UPDATE ON machines
    FOR EACH ROW
BEGIN
    UPDATE machines SET updated_at = CURRENT_TIMESTAMP WHERE machine_id = NEW.machine_id;
END;

-- Trigger to update last_sync when sync log entry is created with completed status
CREATE TRIGGER IF NOT EXISTS update_machine_last_sync
    AFTER INSERT ON sync_log
    FOR EACH ROW
    WHEN NEW.status = 'completed'
BEGIN
    UPDATE machines SET last_sync = NEW.timestamp WHERE machine_id = NEW.machine_id;
END;
