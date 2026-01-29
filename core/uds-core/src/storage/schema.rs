//! Database schema definitions for UDS
//! 
//! This module contains the SQL schema and migration definitions
//! for the UDS SQLite database.

/// Database schema manager
pub struct DatabaseSchema;

impl DatabaseSchema {
    /// Get the complete database schema
    pub fn get_schema() -> &'static str {
        r#"
-- UDS Database Schema
-- Version 1.0

-- Transport sessions table
CREATE TABLE IF NOT EXISTS transport_sessions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL CHECK (status IN ('active', 'paused', 'completed', 'failed')),
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at DATETIME,
    capture_options TEXT, -- JSON
    restore_options TEXT, -- JSON
    system_info TEXT, -- JSON
    metadata TEXT, -- JSON
    tags TEXT, -- JSON array
    checksum TEXT,
    file_count INTEGER DEFAULT 0,
    total_size_bytes INTEGER DEFAULT 0
);

-- Capture data table
CREATE TABLE IF NOT EXISTS capture_data (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    capture_type TEXT NOT NULL, -- 'packages', 'dotfiles', 'desktop', 'vault', etc.
    data_path TEXT NOT NULL, -- Path to stored data file
    data_size_bytes INTEGER,
    data_hash TEXT, -- SHA-256 hash of the data
    compression_type TEXT DEFAULT 'none', -- 'none', 'gzip', 'lz4'
    encryption_type TEXT DEFAULT 'none', -- 'none', 'age', 'aes'
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metadata TEXT, -- JSON
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- System metadata table
CREATE TABLE IF NOT EXISTS system_metadata (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    hostname TEXT,
    username TEXT,
    distribution TEXT,
    architecture TEXT,
    kernel_version TEXT,
    desktop_environment TEXT,
    shell TEXT,
    cpu_info TEXT, -- JSON
    memory_info TEXT, -- JSON
    disk_info TEXT, -- JSON
    network_info TEXT, -- JSON
    package_managers TEXT, -- JSON array
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- Package information table
CREATE TABLE IF NOT EXISTS packages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT,
    architecture TEXT,
    manager TEXT NOT NULL, -- 'apt', 'snap', 'flatpak', etc.
    source TEXT,
    size_bytes INTEGER,
    description TEXT,
    status TEXT, -- 'installed', 'available', etc.
    dependencies TEXT, -- JSON array
    provides TEXT, -- JSON array
    category TEXT,
    maintainer TEXT,
    homepage TEXT,
    manually_installed BOOLEAN DEFAULT FALSE,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- Dotfile information table
CREATE TABLE IF NOT EXISTS dotfiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    absolute_path TEXT NOT NULL,
    size_bytes INTEGER,
    sha256_hash TEXT,
    permissions TEXT,
    is_symlink BOOLEAN DEFAULT FALSE,
    symlink_target TEXT,
    modified_time DATETIME,
    file_type TEXT, -- 'file', 'directory', 'symlink'
    mime_type TEXT,
    is_binary BOOLEAN DEFAULT FALSE,
    preview TEXT, -- First few lines for text files
    tags TEXT, -- JSON array
    encrypt BOOLEAN DEFAULT FALSE,
    priority INTEGER DEFAULT 0,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- Desktop settings table
CREATE TABLE IF NOT EXISTS desktop_settings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    desktop_environment TEXT,
    setting_key TEXT NOT NULL,
    setting_value TEXT,
    setting_type TEXT, -- 'string', 'integer', 'boolean', 'json'
    category TEXT, -- 'theme', 'fonts', 'panels', etc.
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- Encrypted vault entries table
CREATE TABLE IF NOT EXISTS vault_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    secret_id TEXT NOT NULL,
    secret_type TEXT NOT NULL, -- 'ssh_key', 'gpg_key', 'password', etc.
    name TEXT NOT NULL,
    encrypted_data TEXT NOT NULL, -- Base64 encoded encrypted data
    nonce TEXT,
    algorithm TEXT,
    tags TEXT, -- JSON array
    original_path TEXT,
    permissions TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- Change log table
CREATE TABLE IF NOT EXISTS change_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    change_type TEXT NOT NULL, -- 'added', 'modified', 'deleted', etc.
    file_path TEXT NOT NULL,
    previous_hash TEXT,
    current_hash TEXT,
    file_size_bytes INTEGER,
    modified_time DATETIME,
    change_time DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metadata TEXT, -- JSON
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);

-- Sync operations table
CREATE TABLE IF NOT EXISTS sync_operations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT,
    sync_type TEXT NOT NULL, -- 'capture', 'restore', 'sync'
    status TEXT NOT NULL CHECK (status IN ('pending', 'running', 'completed', 'failed')),
    started_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at DATETIME,
    duration_ms INTEGER,
    error_message TEXT,
    result_data TEXT, -- JSON
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE SET NULL
);

-- Configuration table
CREATE TABLE IF NOT EXISTS configuration (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    value_type TEXT DEFAULT 'string', -- 'string', 'integer', 'boolean', 'json'
    description TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for better performance
CREATE INDEX IF NOT EXISTS idx_transport_sessions_status ON transport_sessions(status);
CREATE INDEX IF NOT EXISTS idx_transport_sessions_created_at ON transport_sessions(created_at);
CREATE INDEX IF NOT EXISTS idx_transport_sessions_updated_at ON transport_sessions(updated_at);
CREATE INDEX IF NOT EXISTS idx_capture_data_session_id ON capture_data(session_id);
CREATE INDEX IF NOT EXISTS idx_capture_data_type ON capture_data(capture_type);
CREATE INDEX IF NOT EXISTS idx_system_metadata_session_id ON system_metadata(session_id);
CREATE INDEX IF NOT EXISTS idx_packages_session_id ON packages(session_id);
CREATE INDEX IF NOT EXISTS idx_packages_name ON packages(name);
CREATE INDEX IF NOT EXISTS idx_packages_manager ON packages(manager);
CREATE INDEX IF NOT EXISTS idx_dotfiles_session_id ON dotfiles(session_id);
CREATE INDEX IF NOT EXISTS idx_dotfiles_relative_path ON dotfiles(relative_path);
CREATE INDEX IF NOT EXISTS idx_dotfiles_sha256_hash ON dotfiles(sha256_hash);
CREATE INDEX IF NOT EXISTS idx_desktop_settings_session_id ON desktop_settings(session_id);
CREATE INDEX IF NOT EXISTS idx_desktop_settings_key ON desktop_settings(setting_key);
CREATE INDEX IF NOT EXISTS idx_vault_entries_session_id ON vault_entries(session_id);
CREATE INDEX IF NOT EXISTS idx_vault_entries_secret_type ON vault_entries(secret_type);
CREATE INDEX IF NOT EXISTS idx_change_log_session_id ON change_log(session_id);
CREATE INDEX IF NOT EXISTS idx_change_log_change_time ON change_log(change_time);
CREATE INDEX IF NOT EXISTS idx_sync_operations_session_id ON sync_operations(session_id);
CREATE INDEX IF NOT EXISTS idx_sync_operations_status ON sync_operations(status);
CREATE INDEX IF NOT EXISTS idx_sync_operations_started_at ON sync_operations(started_at);

-- Triggers for automatic timestamp updates
CREATE TRIGGER IF NOT EXISTS update_transport_sessions_updated_at
    AFTER UPDATE ON transport_sessions
    FOR EACH ROW
BEGIN
    UPDATE transport_sessions SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS update_configuration_updated_at
    AFTER UPDATE ON configuration
    FOR EACH ROW
BEGIN
    UPDATE configuration SET updated_at = CURRENT_TIMESTAMP WHERE key = NEW.key;
END;

-- Views for common queries
CREATE VIEW IF NOT EXISTS session_summary AS
SELECT 
    ts.id,
    ts.name,
    ts.status,
    ts.created_at,
    ts.updated_at,
    ts.completed_at,
    ts.file_count,
    ts.total_size_bytes,
    COUNT(DISTINCT cd.capture_type) as capture_types_count,
    COUNT(DISTINCT p.manager) as package_managers_count,
    COUNT(DISTINCT d.file_type) as dotfile_types_count
FROM transport_sessions ts
LEFT JOIN capture_data cd ON ts.id = cd.session_id
LEFT JOIN packages p ON ts.id = p.session_id
LEFT JOIN dotfiles d ON ts.id = d.session_id
GROUP BY ts.id;

CREATE VIEW IF NOT EXISTS active_sessions AS
SELECT * FROM transport_sessions 
WHERE status IN ('active', 'paused')
ORDER BY updated_at DESC;

CREATE VIEW IF NOT EXISTS recent_sessions AS
SELECT * FROM transport_sessions 
ORDER BY created_at DESC 
LIMIT 10;
"#
    }

    /// Get migration SQL for a specific version
    pub fn get_migration(version: u32) -> Option<&'static str> {
        match version {
            1 => Some(r#"
-- Migration 1: Initial schema
-- This is handled by get_schema() which creates the complete schema
"#),
            2 => Some(r#"
-- Migration 2: Add checksum and file tracking
ALTER TABLE transport_sessions ADD COLUMN checksum TEXT;
ALTER TABLE transport_sessions ADD COLUMN file_count INTEGER DEFAULT 0;
ALTER TABLE transport_sessions ADD COLUMN total_size_bytes INTEGER DEFAULT 0;
"#),
            3 => Some(r#"
-- Migration 3: Add priority and tags to dotfiles
ALTER TABLE dotfiles ADD COLUMN tags TEXT;
ALTER TABLE dotfiles ADD COLUMN priority INTEGER DEFAULT 0;
ALTER TABLE dotfiles ADD COLUMN encrypt BOOLEAN DEFAULT FALSE;
"#),
            _ => None,
        }
    }

    /// Get all available migrations
    pub fn get_all_migrations() -> Vec<u32> {
        vec![1, 2, 3]
    }

    /// Validate schema integrity
    pub fn validate_schema() -> Result<(), String> {
        // TODO: Implement schema validation
        // This would involve:
        // - Checking if all required tables exist
        // - Verifying table structures
        // - Checking indexes and triggers
        Ok(())
    }

    /// Get table creation SQL for a specific table
    pub fn get_table_sql(table_name: &str) -> Option<&'static str> {
        match table_name {
            "transport_sessions" => Some(r#"
CREATE TABLE transport_sessions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL CHECK (status IN ('active', 'paused', 'completed', 'failed')),
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at DATETIME,
    capture_options TEXT,
    restore_options TEXT,
    system_info TEXT,
    metadata TEXT,
    tags TEXT,
    checksum TEXT,
    file_count INTEGER DEFAULT 0,
    total_size_bytes INTEGER DEFAULT 0
);
"#),
            "capture_data" => Some(r#"
CREATE TABLE capture_data (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    capture_type TEXT NOT NULL,
    data_path TEXT NOT NULL,
    data_size_bytes INTEGER,
    data_hash TEXT,
    compression_type TEXT DEFAULT 'none',
    encryption_type TEXT DEFAULT 'none',
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metadata TEXT,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);
"#),
            "packages" => Some(r#"
CREATE TABLE packages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT,
    architecture TEXT,
    manager TEXT NOT NULL,
    source TEXT,
    size_bytes INTEGER,
    description TEXT,
    status TEXT,
    dependencies TEXT,
    provides TEXT,
    category TEXT,
    maintainer TEXT,
    homepage TEXT,
    manually_installed BOOLEAN DEFAULT FALSE,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);
"#),
            "dotfiles" => Some(r#"
CREATE TABLE dotfiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    absolute_path TEXT NOT NULL,
    size_bytes INTEGER,
    sha256_hash TEXT,
    permissions TEXT,
    is_symlink BOOLEAN DEFAULT FALSE,
    symlink_target TEXT,
    modified_time DATETIME,
    file_type TEXT,
    mime_type TEXT,
    is_binary BOOLEAN DEFAULT FALSE,
    preview TEXT,
    tags TEXT,
    encrypt BOOLEAN DEFAULT FALSE,
    priority INTEGER DEFAULT 0,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES transport_sessions(id) ON DELETE CASCADE
);
"#),
            _ => None,
        }
    }

    /// Get index creation SQL for a specific table
    pub fn get_indexes_sql(table_name: &str) -> Option<&'static str> {
        match table_name {
            "transport_sessions" => Some(r#"
CREATE INDEX idx_transport_sessions_status ON transport_sessions(status);
CREATE INDEX idx_transport_sessions_created_at ON transport_sessions(created_at);
CREATE INDEX idx_transport_sessions_updated_at ON transport_sessions(updated_at);
"#),
            "capture_data" => Some(r#"
CREATE INDEX idx_capture_data_session_id ON capture_data(session_id);
CREATE INDEX idx_capture_data_type ON capture_data(capture_type);
"#),
            "packages" => Some(r#"
CREATE INDEX idx_packages_session_id ON packages(session_id);
CREATE INDEX idx_packages_name ON packages(name);
CREATE INDEX idx_packages_manager ON packages(manager);
"#),
            "dotfiles" => Some(r#"
CREATE INDEX idx_dotfiles_session_id ON dotfiles(session_id);
CREATE INDEX idx_dotfiles_relative_path ON dotfiles(relative_path);
CREATE INDEX idx_dotfiles_sha256_hash ON dotfiles(sha256_hash);
"#),
            _ => None,
        }
    }

    /// Get current schema version
    pub fn get_current_version() -> u32 {
        3
    }

    /// Check if a table exists in the schema
    pub fn table_exists(table_name: &str) -> bool {
        matches!(table_name, 
            "transport_sessions" | "capture_data" | "system_metadata" | 
            "packages" | "dotfiles" | "desktop_settings" | "vault_entries" |
            "change_log" | "sync_operations" | "configuration"
        )
    }

    /// Get all table names
    pub fn get_all_tables() -> Vec<&'static str> {
        vec![
            "transport_sessions",
            "capture_data", 
            "system_metadata",
            "packages",
            "dotfiles",
            "desktop_settings",
            "vault_entries",
            "change_log",
            "sync_operations",
            "configuration",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_schema() {
        let schema = DatabaseSchema::get_schema();
        assert!(schema.contains("CREATE TABLE IF NOT EXISTS transport_sessions"));
        assert!(schema.contains("CREATE TABLE IF NOT EXISTS packages"));
        assert!(schema.contains("CREATE TABLE IF NOT EXISTS dotfiles"));
    }

    #[test]
    fn test_get_migration() {
        let migration = DatabaseSchema::get_migration(1);
        assert!(migration.is_some());
        
        let migration = DatabaseSchema::get_migration(999);
        assert!(migration.is_none());
    }

    #[test]
    fn test_get_all_migrations() {
        let migrations = DatabaseSchema::get_all_migrations();
        assert!(migrations.contains(&1));
        assert!(migrations.contains(&2));
        assert!(migrations.contains(&3));
    }

    #[test]
    fn test_get_current_version() {
        let version = DatabaseSchema::get_current_version();
        assert_eq!(version, 3);
    }

    #[test]
    fn test_table_exists() {
        assert!(DatabaseSchema::table_exists("transport_sessions"));
        assert!(DatabaseSchema::table_exists("packages"));
        assert!(!DatabaseSchema::table_exists("nonexistent_table"));
    }

    #[test]
    fn test_get_all_tables() {
        let tables = DatabaseSchema::get_all_tables();
        assert!(tables.contains(&"transport_sessions"));
        assert!(tables.contains(&"packages"));
        assert!(tables.contains(&"dotfiles"));
    }

    #[test]
    fn test_get_table_sql() {
        let sql = DatabaseSchema::get_table_sql("transport_sessions");
        assert!(sql.is_some());
        assert!(sql.unwrap().contains("CREATE TABLE transport_sessions"));
        
        let sql = DatabaseSchema::get_table_sql("nonexistent");
        assert!(sql.is_none());
    }

    #[test]
    fn test_get_indexes_sql() {
        let sql = DatabaseSchema::get_indexes_sql("transport_sessions");
        assert!(sql.is_some());
        assert!(sql.unwrap().contains("CREATE INDEX"));
        
        let sql = DatabaseSchema::get_indexes_sql("nonexistent");
        assert!(sql.is_none());
    }
}
