use uds_core::sync::{GitSync, SyncManager, ConflictResolver};
use uds_core::models::{Snapshot, SyncConflict, SyncResult};
use tempfile::TempDir;
use std::fs;
use std::path::Path;
use tokio::fs as async_fs;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_git_sync_init() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path().join("test_repo");
        
        let git_sync = GitSync::new(&repo_path);
        
        // Initialize repository
        git_sync.init().await.unwrap();
        
        assert!(repo_path.join(".git").exists(), "Git repository should be initialized");
        
        println!("✅ Git sync initialization test passed");
    }

    #[tokio::test]
    async fn test_git_sync_commit() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path().join("test_repo");
        
        let git_sync = GitSync::new(&repo_path);
        git_sync.init().await.unwrap();
        
        // Create test file
        let test_file = repo_path.join("test.txt");
        async_fs::write(&test_file, "Hello, World!").await.unwrap();
        
        // Commit changes
        let commit_id = git_sync.commit("Test commit").await.unwrap();
        
        assert!(!commit_id.is_empty(), "Commit ID should not be empty");
        
        // Verify commit exists
        let log = git_sync.get_log(10).await.unwrap();
        assert!(!log.is_empty(), "Log should contain commits");
        
        println!("✅ Git sync commit test passed");
    }

    #[tokio::test]
    async fn test_git_sync_push_pull() {
        let temp_dir = TempDir::new().unwrap();
        let local_repo = temp_dir.path().join("local");
        let remote_repo = temp_dir.path().join("remote");
        
        // Initialize remote repository
        let remote_git = GitSync::new(&remote_repo);
        remote_git.init().await.unwrap();
        
        // Initialize local repository
        let local_git = GitSync::new(&local_repo);
        local_git.init().await.unwrap();
        
        // Add remote
        local_git.add_remote("origin", &remote_repo.to_string_lossy()).await.unwrap();
        
        // Create and commit file in local
        let test_file = local_repo.join("test.txt");
        async_fs::write(&test_file, "Local content").await.unwrap();
        local_git.commit("Test commit").await.unwrap();
        
        // Push to remote
        local_git.push("origin", "main").await.unwrap();
        
        // Clone to another directory
        let clone_repo = temp_dir.path().join("clone");
        let clone_git = GitSync::new(&clone_repo);
        clone_git.clone(&remote_repo.to_string_lossy()).await.unwrap();
        
        // Verify file exists in clone
        let cloned_file = clone_repo.join("test.txt");
        assert!(cloned_file.exists(), "File should exist in cloned repository");
        
        let content = async_fs::read_to_string(&cloned_file).await.unwrap();
        assert_eq!(content, "Local content");
        
        println!("✅ Git sync push/pull test passed");
    }

    #[tokio::test]
    async fn test_git_sync_branch_operations() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path().join("test_repo");
        
        let git_sync = GitSync::new(&repo_path);
        git_sync.init().await.unwrap();
        
        // Create initial commit on main
        let test_file = repo_path.join("main.txt");
        async_fs::write(&test_file, "Main branch content").await.unwrap();
        git_sync.commit("Initial commit").await.unwrap();
        
        // Create and switch to feature branch
        git_sync.create_branch("feature").await.unwrap();
        git_sync.checkout("feature").await.unwrap();
        
        // Create commit on feature branch
        let feature_file = repo_path.join("feature.txt");
        async_fs::write(&feature_file, "Feature branch content").await.unwrap();
        git_sync.commit("Feature commit").await.unwrap();
        
        // Switch back to main
        git_sync.checkout("main").await.unwrap();
        
        // Merge feature branch
        git_sync.merge("feature").await.unwrap();
        
        // Verify both files exist
        assert!(test_file.exists(), "Main file should exist");
        assert!(feature_file.exists(), "Feature file should exist");
        
        println!("✅ Git sync branch operations test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_init() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir = temp_dir.path().join("sync");
        
        let sync_manager = SyncManager::new(&sync_dir);
        sync_manager.init().await.unwrap();
        
        assert!(sync_dir.join(".git").exists(), "Sync manager should initialize git repo");
        assert!(sync_dir.join("uds_config.json").exists(), "Sync manager should create config");
        
        println!("✅ Sync manager initialization test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_add_snapshot() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir = temp_dir.path().join("sync");
        
        let sync_manager = SyncManager::new(&sync_dir);
        sync_manager.init().await.unwrap();
        
        // Create test snapshot
        let snapshot = Snapshot {
            id: "test_snapshot_001".to_string(),
            created_at: chrono::Utc::now(),
            description: "Test snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        // Add snapshot to sync
        sync_manager.add_snapshot(&snapshot).await.unwrap();
        
        // Verify snapshot was added
        let snapshots = sync_manager.list_snapshots().await.unwrap();
        assert!(!snapshots.is_empty(), "Should have at least one snapshot");
        
        let added_snapshot = snapshots.iter().find(|s| s.id == snapshot.id).unwrap();
        assert_eq!(added_snapshot.description, snapshot.description);
        
        println!("✅ Sync manager add snapshot test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_conflict_detection() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir = temp_dir.path().join("sync");
        
        let sync_manager = SyncManager::new(&sync_dir);
        sync_manager.init().await.unwrap();
        
        // Create two conflicting snapshots
        let snapshot1 = Snapshot {
            id: "snapshot_001".to_string(),
            created_at: chrono::Utc::now(),
            description: "First snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        let snapshot2 = Snapshot {
            id: "snapshot_001".to_string(), // Same ID as snapshot1
            created_at: chrono::Utc::now(),
            description: "Second snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        // Add first snapshot
        sync_manager.add_snapshot(&snapshot1).await.unwrap();
        
        // Try to add conflicting snapshot
        let result = sync_manager.add_snapshot(&snapshot2).await;
        
        assert!(result.is_err(), "Should detect conflict when adding snapshot with same ID");
        
        println!("✅ Sync manager conflict detection test passed");
    }

    #[tokio::test]
    async fn test_conflict_resolver() {
        let resolver = ConflictResolver::new();
        
        // Create test conflict
        let conflict = SyncConflict {
            path: "test.txt".to_string(),
            local_content: "Local content".to_string(),
            remote_content: "Remote content".to_string(),
            conflict_type: "content".to_string(),
        };
        
        // Test automatic resolution strategies
        let resolved = resolver.resolve_auto(&conflict, "local").unwrap();
        assert_eq!(resolved, "Local content");
        
        let resolved = resolver.resolve_auto(&conflict, "remote").unwrap();
        assert_eq!(resolved, "Remote content");
        
        // Test merge resolution
        let merge_conflict = SyncConflict {
            path: "config.txt".to_string(),
            local_content: "key1=value1\nkey2=local_value".to_string(),
            remote_content: "key1=value1\nkey3=remote_value".to_string(),
            conflict_type: "content".to_string(),
        };
        
        let merged = resolver.resolve_merge(&merge_conflict).unwrap();
        assert!(merged.contains("key1=value1"));
        assert!(merged.contains("key2=local_value"));
        assert!(merged.contains("key3=remote_value"));
        
        println!("✅ Conflict resolver test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_sync_cycle() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir1 = temp_dir.path().join("sync1");
        let sync_dir2 = temp_dir.path().join("sync2");
        
        // Initialize two sync managers
        let sync1 = SyncManager::new(&sync_dir1);
        let sync2 = SyncManager::new(&sync_dir2);
        
        sync1.init().await.unwrap();
        sync2.init().await.unwrap();
        
        // Create snapshot in first sync
        let snapshot = Snapshot {
            id: "sync_test_snapshot".to_string(),
            created_at: chrono::Utc::now(),
            description: "Sync test snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        sync1.add_snapshot(&snapshot).await.unwrap();
        
        // Sync from sync1 to sync2
        let sync_result = sync2.sync_from(&sync_dir1).await.unwrap();
        
        assert!(sync_result.success, "Sync should succeed");
        assert_eq!(sync_result.snapshots_synced, 1, "Should sync one snapshot");
        
        // Verify snapshot exists in sync2
        let snapshots = sync2.list_snapshots().await.unwrap();
        let synced_snapshot = snapshots.iter().find(|s| s.id == snapshot.id);
        assert!(synced_snapshot.is_some(), "Snapshot should be synced");
        
        println!("✅ Sync manager sync cycle test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_incremental_sync() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir1 = temp_dir.path().join("sync1");
        let sync_dir2 = temp_dir.path().join("sync2");
        
        // Initialize two sync managers
        let sync1 = SyncManager::new(&sync_dir1);
        let sync2 = SyncManager::new(&sync_dir2);
        
        sync1.init().await.unwrap();
        sync2.init().await.unwrap();
        
        // Initial sync
        let snapshot1 = Snapshot {
            id: "incremental_001".to_string(),
            created_at: chrono::Utc::now(),
            description: "First snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        sync1.add_snapshot(&snapshot1).await.unwrap();
        sync2.sync_from(&sync_dir1).await.unwrap();
        
        // Add second snapshot
        let snapshot2 = Snapshot {
            id: "incremental_002".to_string(),
            created_at: chrono::Utc::now(),
            description: "Second snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        sync1.add_snapshot(&snapshot2).await.unwrap();
        
        // Incremental sync
        let sync_result = sync2.sync_from(&sync_dir1).await.unwrap();
        
        assert!(sync_result.success, "Incremental sync should succeed");
        assert_eq!(sync_result.snapshots_synced, 1, "Should sync only new snapshot");
        
        // Verify both snapshots exist
        let snapshots = sync2.list_snapshots().await.unwrap();
        assert_eq!(snapshots.len(), 2, "Should have both snapshots");
        
        println!("✅ Incremental sync test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_error_handling() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir = temp_dir.path().join("sync");
        
        let sync_manager = SyncManager::new(&sync_dir);
        
        // Try to sync without initializing
        let result = sync_manager.list_snapshots().await;
        assert!(result.is_err(), "Should fail without initialization");
        
        // Try to add invalid snapshot
        let invalid_snapshot = Snapshot {
            id: "".to_string(), // Empty ID
            created_at: chrono::Utc::now(),
            description: "Invalid snapshot".to_string(),
            packages: vec![],
            configs: vec![],
            files: vec![],
            metadata: std::collections::HashMap::new(),
        };
        
        sync_manager.init().await.unwrap();
        let result = sync_manager.add_snapshot(&invalid_snapshot).await;
        assert!(result.is_err(), "Should reject invalid snapshot");
        
        println!("✅ Error handling test passed");
    }

    #[tokio::test]
    async fn test_sync_manager_performance() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir = temp_dir.path().join("sync");
        
        let sync_manager = SyncManager::new(&sync_dir);
        sync_manager.init().await.unwrap();
        
        // Add multiple snapshots
        let start = std::time::Instant::now();
        
        for i in 0..50 {
            let snapshot = Snapshot {
                id: format!("perf_snapshot_{:03}", i),
                created_at: chrono::Utc::now(),
                description: format!("Performance test snapshot {}", i),
                packages: vec![],
                configs: vec![],
                files: vec![],
                metadata: std::collections::HashMap::new(),
            };
            
            sync_manager.add_snapshot(&snapshot).await.unwrap();
        }
        
        let add_duration = start.elapsed();
        
        // Test listing performance
        let start = std::time::Instant::now();
        let snapshots = sync_manager.list_snapshots().await.unwrap();
        let list_duration = start.elapsed();
        
        assert_eq!(snapshots.len(), 50, "Should have all snapshots");
        assert!(add_duration.as_secs() < 30, "Adding snapshots should complete within 30 seconds");
        assert!(list_duration.as_secs() < 5, "Listing snapshots should complete within 5 seconds");
        
        println!("✅ Performance test passed: added 50 snapshots in {:?}, listed in {:?}", 
                add_duration, list_duration);
    }

    #[tokio::test]
    async fn test_git_sync_large_files() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path().join("test_repo");
        
        let git_sync = GitSync::new(&repo_path);
        git_sync.init().await.unwrap();
        
        // Create large file (10MB)
        let large_content = "X".repeat(10 * 1024 * 1024);
        let large_file = repo_path.join("large.txt");
        async_fs::write(&large_file, &large_content).await.unwrap();
        
        // Commit large file
        let start = std::time::Instant::now();
        let commit_id = git_sync.commit("Large file commit").await.unwrap();
        let duration = start.elapsed();
        
        assert!(!commit_id.is_empty(), "Should commit large file successfully");
        assert!(duration.as_secs() < 60, "Large file commit should complete within 60 seconds");
        
        println!("✅ Large file test passed: committed 10MB file in {:?}", duration);
    }

    #[tokio::test]
    async fn test_sync_manager_concurrent_operations() {
        let temp_dir = TempDir::new().unwrap();
        let sync_dir = temp_dir.path().join("sync");
        
        let sync_manager = SyncManager::new(&sync_dir);
        sync_manager.init().await.unwrap();
        
        // Test concurrent snapshot additions
        let mut handles = vec![];
        
        for i in 0..10 {
            let sync_manager = sync_manager.clone();
            let handle = tokio::spawn(async move {
                let snapshot = Snapshot {
                    id: format!("concurrent_{:03}", i),
                    created_at: chrono::Utc::now(),
                    description: format!("Concurrent snapshot {}", i),
                    packages: vec![],
                    configs: vec![],
                    files: vec![],
                    metadata: std::collections::HashMap::new(),
                };
                
                sync_manager.add_snapshot(&snapshot).await
            });
            
            handles.push(handle);
        }
        
        // Wait for all operations to complete
        let results = futures::future::join_all(handles).await;
        
        // Check results
        let mut success_count = 0;
        for result in results {
            match result.unwrap() {
                Ok(_) => success_count += 1,
                Err(_) => {}, // Some might fail due to conflicts
            }
        }
        
        assert!(success_count >= 5, "At least half of concurrent operations should succeed");
        
        let snapshots = sync_manager.list_snapshots().await.unwrap();
        assert!(snapshots.len() >= 5, "Should have at least 5 snapshots");
        
        println!("✅ Concurrent operations test passed: {}/10 operations succeeded", success_count);
    }
}
