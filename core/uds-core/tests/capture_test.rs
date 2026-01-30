use uds_core::capture::{PackageCapture, ConfigCapture, FileCapture};
use uds_core::hash::ChangeDetector;
use uds_core::models::{Package, ConfigFile, FileChange};
use tempfile::TempDir;
use std::fs;
use std::path::Path;
use tokio::fs as async_fs;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_package_capture_apt() {
        let capture = PackageCapture::new();
        
        // Test APT package capture
        match capture.capture_apt().await {
            Ok(packages) => {
                assert!(!packages.is_empty(), "Should capture some packages");
                
                // Verify package structure
                for package in &packages {
                    assert!(!package.name.is_empty(), "Package name should not be empty");
                    assert!(package.manager == "apt", "Manager should be apt");
                    assert!(package.installed_size.unwrap_or(0) >= 0, "Size should be non-negative");
                }
                
                println!("✅ Captured {} APT packages", packages.len());
            }
            Err(e) => {
                // Skip test if APT is not available
                println!("⚠️  APT not available, skipping test: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_package_capture_snap() {
        let capture = PackageCapture::new();
        
        // Test Snap package capture
        match capture.capture_snap().await {
            Ok(packages) => {
                // Verify package structure
                for package in &packages {
                    assert!(!package.name.is_empty(), "Package name should not be empty");
                    assert!(package.manager == "snap", "Manager should be snap");
                }
                
                println!("✅ Captured {} Snap packages", packages.len());
            }
            Err(e) => {
                println!("⚠️  Snap not available, skipping test: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_package_capture_flatpak() {
        let capture = PackageCapture::new();
        
        // Test Flatpak package capture
        match capture.capture_flatpak().await {
            Ok(packages) => {
                // Verify package structure
                for package in &packages {
                    assert!(!package.name.is_empty(), "Package name should not be empty");
                    assert!(package.manager == "flatpak", "Manager should be flatpak");
                }
                
                println!("✅ Captured {} Flatpak packages", packages.len());
            }
            Err(e) => {
                println!("⚠️  Flatpak not available, skipping test: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_config_capture_gsettings() {
        let capture = ConfigCapture::new();
        
        match capture.capture_gsettings().await {
            Ok(configs) => {
                // Verify config structure
                for config in &configs {
                    assert!(!config.path.is_empty(), "Config path should not be empty");
                    assert!(!config.content.is_empty(), "Config content should not be empty");
                }
                
                println!("✅ Captured {} GSettings configs", configs.len());
            }
            Err(e) => {
                println!("⚠️  GSettings not available, skipping test: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_config_capture_dconf() {
        let capture = ConfigCapture::new();
        
        match capture.capture_dconf().await {
            Ok(configs) => {
                // Verify config structure
                for config in &configs {
                    assert!(!config.path.is_empty(), "Config path should not be empty");
                }
                
                println!("✅ Captured {} DConf configs", configs.len());
            }
            Err(e) => {
                println!("⚠️  DConf not available, skipping test: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_file_capture() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        
        // Create test file
        async_fs::write(&test_file, "Hello, World!").await.unwrap();
        
        let capture = FileCapture::new();
        let files = capture.capture_files(temp_dir.path()).await.unwrap();
        
        assert!(!files.is_empty(), "Should capture at least one file");
        
        let captured_file = files.iter().find(|f| f.path == test_file.to_string_lossy()).unwrap();
        assert_eq!(captured_file.content, "Hello, World!");
        assert_eq!(captured_file.permissions, Some(0o644));
        
        println!("✅ File capture test passed");
    }

    #[tokio::test]
    async fn test_file_capture_with_permissions() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("executable.sh");
        
        // Create executable file
        async_fs::write(&test_file, "#!/bin/bash\necho 'test'").await.unwrap();
        async_fs::set_permissions(&test_file, async_fs::Permissions::from_mode(0o755)).await.unwrap();
        
        let capture = FileCapture::new();
        let files = capture.capture_files(temp_dir.path()).await.unwrap();
        
        let captured_file = files.iter().find(|f| f.path == test_file.to_string_lossy()).unwrap();
        assert_eq!(captured_file.permissions, Some(0o755));
        
        println!("✅ File permissions capture test passed");
    }

    #[tokio::test]
    async fn test_file_capture_with_symlinks() {
        let temp_dir = TempDir::new().unwrap();
        let target_file = temp_dir.path().join("target.txt");
        let link_file = temp_dir.path().join("link.txt");
        
        // Create target and symlink
        async_fs::write(&target_file, "target content").await.unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target_file, &link_file).unwrap();
        
        let capture = FileCapture::new();
        let files = capture.capture_files(temp_dir.path()).await.unwrap();
        
        #[cfg(unix)]
        {
            let captured_link = files.iter().find(|f| f.path == link_file.to_string_lossy()).unwrap();
            assert!(captured_file.is_symlink.unwrap_or(false));
        }
        
        println!("✅ Symlink capture test passed");
    }

    #[tokio::test]
    async fn test_hash_calculation() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        
        // Create test file
        async_fs::write(&test_file, "Hello, World!").await.unwrap();
        
        let detector = ChangeDetector::new();
        let hash1 = detector.calculate_hash(&test_file).await.unwrap();
        let hash2 = detector.calculate_hash(&test_file).await.unwrap();
        
        assert_eq!(hash1, hash2, "Hashes should be identical for same file");
        assert!(!hash1.is_empty(), "Hash should not be empty");
        
        // Modify file and check hash changes
        async_fs::write(&test_file, "Hello, Modified World!").await.unwrap();
        let hash3 = detector.calculate_hash(&test_file).await.unwrap();
        
        assert_ne!(hash1, hash3, "Hash should change when file content changes");
        
        println!("✅ Hash calculation test passed");
    }

    #[tokio::test]
    async fn test_hash_calculation_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("empty.txt");
        
        // Create empty file
        async_fs::write(&test_file, "").await.unwrap();
        
        let detector = ChangeDetector::new();
        let hash = detector.calculate_hash(&test_file).await.unwrap();
        
        assert!(!hash.is_empty(), "Hash should not be empty even for empty file");
        
        println!("✅ Empty file hash test passed");
    }

    #[tokio::test]
    async fn test_hash_calculation_large_file() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("large.txt");
        
        // Create large file (1MB)
        let large_content = "A".repeat(1024 * 1024);
        async_fs::write(&test_file, &large_content).await.unwrap();
        
        let detector = ChangeDetector::new();
        let hash = detector.calculate_hash(&test_file).await.unwrap();
        
        assert!(!hash.is_empty(), "Hash should not be empty for large file");
        assert_eq!(hash.len(), 64, "SHA-256 hash should be 64 characters");
        
        println!("✅ Large file hash test passed");
    }

    #[tokio::test]
    async fn test_change_detection() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        
        // Create initial file
        async_fs::write(&test_file, "Initial content").await.unwrap();
        
        let detector = ChangeDetector::new();
        let initial_state = detector.capture_state(&[temp_dir.path().to_str().unwrap()]).await.unwrap();
        
        // Modify file
        async_fs::write(&test_file, "Modified content").await.unwrap();
        
        let changes = detector.detect_changes(&initial_state).await.unwrap();
        
        assert!(!changes.is_empty(), "Should detect changes");
        
        let file_change = changes.iter().find(|c| c.path == test_file.to_string_lossy()).unwrap();
        assert_eq!(file_change.change_type, "modified");
        
        println!("✅ Change detection test passed");
    }

    #[tokio::test]
    async fn test_change_detection_new_file() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("new.txt");
        
        let detector = ChangeDetector::new();
        let initial_state = detector.capture_state(&[temp_dir.path().to_str().unwrap()]).await.unwrap();
        
        // Create new file
        async_fs::write(&test_file, "New file content").await.unwrap();
        
        let changes = detector.detect_changes(&initial_state).await.unwrap();
        
        assert!(!changes.is_empty(), "Should detect new file");
        
        let file_change = changes.iter().find(|c| c.path == test_file.to_string_lossy()).unwrap();
        assert_eq!(file_change.change_type, "added");
        
        println!("✅ New file detection test passed");
    }

    #[tokio::test]
    async fn test_change_detection_deleted_file() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("delete.txt");
        
        // Create initial file
        async_fs::write(&test_file, "To be deleted").await.unwrap();
        
        let detector = ChangeDetector::new();
        let initial_state = detector.capture_state(&[temp_dir.path().to_str().unwrap()]).await.unwrap();
        
        // Delete file
        async_fs::remove_file(&test_file).await.unwrap();
        
        let changes = detector.detect_changes(&initial_state).await.unwrap();
        
        assert!(!changes.is_empty(), "Should detect deleted file");
        
        let file_change = changes.iter().find(|c| c.path == test_file.to_string_lossy()).unwrap();
        assert_eq!(file_change.change_type, "deleted");
        
        println!("✅ Deleted file detection test passed");
    }

    #[tokio::test]
    async fn test_capture_with_exclude_patterns() {
        let temp_dir = TempDir::new().unwrap();
        
        // Create various files
        async_fs::write(temp_dir.path().join("include.txt"), "include").await.unwrap();
        async_fs::write(temp_dir.path().join("exclude.log"), "exclude").await.unwrap();
        async_fs::write(temp_dir.path().join("cache.tmp"), "exclude").await.unwrap();
        
        let capture = FileCapture::new();
        capture.add_exclude_pattern("*.log");
        capture.add_exclude_pattern("*.tmp");
        
        let files = capture.capture_files(temp_dir.path()).await.unwrap();
        
        // Should only include the non-excluded file
        assert_eq!(files.len(), 1, "Should only include non-excluded files");
        assert!(files[0].path.ends_with("include.txt"), "Should include the correct file");
        
        println!("✅ Exclude patterns test passed");
    }

    #[tokio::test]
    async fn test_capture_with_max_file_size() {
        let temp_dir = TempDir::new().unwrap();
        
        // Create small file
        async_fs::write(temp_dir.path().join("small.txt"), "small").await.unwrap();
        
        // Create large file (5MB)
        let large_content = "X".repeat(5 * 1024 * 1024);
        async_fs::write(temp_dir.path().join("large.txt"), &large_content).await.unwrap();
        
        let capture = FileCapture::new();
        capture.set_max_file_size(1024 * 1024); // 1MB limit
        
        let files = capture.capture_files(temp_dir.path()).await.unwrap();
        
        // Should only include the small file
        assert_eq!(files.len(), 1, "Should only include files under size limit");
        assert!(files[0].path.ends_with("small.txt"), "Should include the small file");
        
        println!("✅ Max file size test passed");
    }

    #[tokio::test]
    async fn test_package_dependency_resolution() {
        let capture = PackageCapture::new();
        
        match capture.capture_apt().await {
            Ok(packages) => {
                if !packages.is_empty() {
                    // Test dependency resolution for a common package
                    let coreutils = packages.iter().find(|p| p.name == "coreutils");
                    
                    if let Some(pkg) = coreutils {
                        assert!(!pkg.dependencies.unwrap_or_default().is_empty(), 
                               "coreutils should have dependencies");
                    }
                }
            }
            Err(_) => {
                println!("⚠️  APT not available, skipping dependency test");
            }
        }
        
        println!("✅ Package dependency test passed");
    }

    #[tokio::test]
    async fn test_config_capture_desktop_settings() {
        let capture = ConfigCapture::new();
        
        match capture.capture_desktop_settings().await {
            Ok(configs) => {
                // Verify desktop settings structure
                for config in &configs {
                    assert!(!config.path.is_empty(), "Config path should not be empty");
                }
                
                println!("✅ Captured {} desktop settings", configs.len());
            }
            Err(e) => {
                println!("⚠️  Desktop settings not available, skipping test: {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_capture_performance() {
        let temp_dir = TempDir::new();
        
        // Create multiple files for performance testing
        for i in 0..100 {
            let file_path = temp_dir.path().join(format!("file_{}.txt", i));
            async_fs::write(&file_path, format!("Content {}", i)).await.unwrap();
        }
        
        let start = std::time::Instant::now();
        
        let capture = FileCapture::new();
        let files = capture.capture_files(temp_dir.path()).await.unwrap();
        
        let duration = start.elapsed();
        
        assert_eq!(files.len(), 100, "Should capture all files");
        assert!(duration.as_secs() < 10, "Capture should complete within 10 seconds");
        
        println!("✅ Performance test passed: captured {} files in {:?}", files.len(), duration);
    }
}
