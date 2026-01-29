-- Additional indexes for performance optimization
-- Migration: 002_add_indexes

-- Composite indexes for common queries
CREATE INDEX IF NOT EXISTS idx_snapshots_machine_created_size ON snapshots(machine_id, created_at DESC, snapshot_size_bytes);
CREATE INDEX IF NOT EXISTS idx_tracked_files_snapshot_type ON tracked_files(snapshot_id, file_type);
CREATE INDEX IF NOT EXISTS idx_packages_snapshot_name ON packages(snapshot_id, package_name);
CREATE INDEX IF NOT EXISTS idx_sync_log_machine_status_time ON sync_log(machine_id, status, timestamp DESC);

-- Full-text search indexes (if supported)
-- Note: SQLite FTS5 would require separate virtual tables
