//! Simple test for the database implementation

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_database_basic_operations() {
        let temp_dir = tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let db_url = db_path.to_string_lossy().to_string();

        // Test database creation
        let db = Database::new(&db_url).await.unwrap();
        db.init().await.unwrap();

        // Test machine registration
        let machine = NewMachine {
            machine_id: "test-machine".to_string(),
            hostname: "test-host".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            kernel_version: Some("5.15.0".to_string()),
            architecture: Some("x86_64".to_string()),
            cpu_cores: Some(4),
            memory_mb: Some(8192),
            disk_gb: Some(500),
        };

        let registered = db.register_machine(&machine).await.unwrap();
        assert_eq!(registered.machine_id, machine.machine_id);
        assert_eq!(registered.hostname, machine.hostname);

        // Test snapshot creation
        let snapshot = NewSnapshot {
            id: "test-snapshot".to_string(),
            machine_id: "test-machine".to_string(),
            ubuntu_version: Some("22.04".to_string()),
            kernel_version: Some("5.15.0".to_string()),
            total_packages: Some(100),
            snapshot_size_bytes: Some(1024 * 1024),
            ..Default::default()
        };

        let created = db.create_snapshot(&snapshot).await.unwrap();
        assert_eq!(created.id, snapshot.id);
        assert_eq!(created.machine_id, snapshot.machine_id);

        // Test tracked file addition
        let file = NewTrackedFile {
            snapshot_id: "test-snapshot".to_string(),
            file_path: ".bashrc".to_string(),
            file_type: "file".to_string(),
            sha256_hash: Some("abc123".to_string()),
            size_bytes: Some(2048),
            ..Default::default()
        };

        let added_file = db.add_tracked_file(&file).await.unwrap();
        assert_eq!(added_file.file_path, file.file_path);
        assert_eq!(added_file.snapshot_id, file.snapshot_id);

        // Test package addition
        let package = NewPackage {
            snapshot_id: "test-snapshot".to_string(),
            package_name: "test-package".to_string(),
            package_manager: "apt".to_string(),
            version: Some("1.0.0".to_string()),
            ..Default::default()
        };

        let added_package = db.add_package(&package).await.unwrap();
        assert_eq!(added_package.package_name, package.package_name);
        assert_eq!(added_package.package_manager, package.package_manager);

        // Test sync logging
        let log = NewSyncLog {
            machine_id: Some("test-machine".to_string()),
            snapshot_id: Some("test-snapshot".to_string()),
            action: "test".to_string(),
            status: "completed".to_string(),
            ..Default::default()
        };

        let logged = db.log_sync_action(&log).await.unwrap();
        assert_eq!(logged.action, log.action);
        assert_eq!(logged.status, log.status);

        // Test statistics
        let stats = db.get_stats().await.unwrap();
        assert_eq!(stats.total_machines, 1);
        assert_eq!(stats.total_snapshots, 1);
        assert_eq!(stats.total_files, 1);
        assert_eq!(stats.total_packages, 1);
        assert_eq!(stats.total_sync_logs, 1);

        // Test listing
        let snapshots = db.list_snapshots(None).await.unwrap();
        assert_eq!(snapshots.len(), 1);
        assert_eq!(snapshots[0].id, "test-snapshot");

        let files = db.get_tracked_files("test-snapshot").await.unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file_path, ".bashrc");

        let packages = db.get_packages("test-snapshot").await.unwrap();
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].package_name, "test-package");

        let logs = db.get_sync_logs(None).await.unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].action, "test");

        // Test deletion
        db.delete_snapshot("test-snapshot").await.unwrap();
        
        let snapshots_after = db.list_snapshots(None).await.unwrap();
        assert_eq!(snapshots_after.len(), 0);

        println!("✅ All database tests passed!");
    }
}
