//! System restoration demonstration example for UDS
//! 
//! This example shows how to use the RestoreManager to restore a system
//! from a snapshot, including package installation, dotfile restoration,
//! desktop settings application, and encrypted vault restoration.

use uds_core::restore::{RestoreManager, RestoreOptions};
use uds_core::config::UdsConfig;
use uds_core::storage::Database;
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create configuration
    let config = UdsConfig {
        data_directory: std::path::PathBuf::from("./uds_data"),
        ..Default::default()
    };

    println!("🔄 UDS System Restoration Demo");
    println!("=================================");

    // Initialize database
    let database = Database::new(&config.data_directory.join("uds.db")).await?;
    
    // Create restore manager
    let mut restore_manager = RestoreManager::new(config.clone(), database)?;

    // Create a test snapshot for demonstration
    let snapshot_id = create_test_snapshot(&database).await?;

    // Configure restore options
    let restore_options = RestoreOptions {
        restore_packages: true,
        restore_dotfiles: true,
        restore_desktop: true,
        restore_vault: true,
        restore_services: false,
        restore_network: false,
        overwrite_existing: false,
        create_backups: true,
        require_confirmation: false, // Skip confirmation for demo
        dry_run: false,
        selective_restore: false,
        restore_items: vec![],
        exclude_items: vec![],
        input_directory: None,
        backup_directory: Some(config.data_directory.join("backups")),
        session_id: None,
        force_restore: false,
        skip_verification: false,
        enable_rollback: true,
    };

    println!("\n📋 Restore Configuration:");
    println!("  Restore packages: {}", restore_options.restore_packages);
    println!("  Restore dotfiles: {}", restore_options.restore_dotfiles);
    println!("  Restore desktop: {}", restore_options.restore_desktop);
    println!("  Restore vault: {}", restore_options.restore_vault);
    println!("  Create backups: {}", restore_options.create_backups);
    println!("  Overwrite existing: {}", restore_options.overwrite_existing);

    // Perform system restoration
    println!("\n🚀 Starting system restoration from snapshot: {}", snapshot_id);
    let restore_report = restore_manager.restore_from_snapshot(&snapshot_id, restore_options).await?;

    // Display restore results
    println!("\n📊 Restore Results:");
    println!("  Session ID: {}", restore_report.result.session_id);
    println!("  Duration: {} seconds", restore_report.result.duration_seconds);
    println!("  Status: {:?}", restore_report.result.summary.status);
    println!("  Total items: {}", restore_report.result.summary.total_items);
    println!("  Successful: {}", restore_report.result.summary.successful_restores);
    println!("  Failed: {}", restore_report.result.summary.failed_restores);
    println!("  Warnings: {}", restore_report.result.warnings.len());
    println!("  Errors: {}", restore_report.result.errors.len());

    // Package restoration details
    if let Some(ref packages) = restore_report.result.packages {
        println!("\n📦 Package Restoration:");
        println!("  Attempted: {}", packages.attempted_count);
        println!("  Successful: {}", packages.success_count);
        println!("  Failed: {}", packages.failed_count);
        println!("  Managers used: {}", packages.managers_used.join(", "));
        
        if !packages.installed_packages.is_empty() {
            println!("  Installed packages:");
            for (i, pkg) in packages.installed_packages.iter().take(5).enumerate() {
                println!("    {}. {}", i + 1, pkg);
            }
            if packages.installed_packages.len() > 5 {
                println!("    ... and {} more", packages.installed_packages.len() - 5);
            }
        }
        
        if !packages.failed_packages.is_empty() {
            println!("  Failed packages:");
            for (pkg, error) in packages.failed_packages.iter().take(3) {
                println!("    {}: {}", pkg, error);
            }
            if packages.failed_packages.len() > 3 {
                println!("    ... and {} more", packages.failed_packages.len() - 3);
            }
        }
    }

    // Dotfile restoration details
    if let Some(ref dotfiles) = restore_report.result.dotfiles {
        println!("\n📄 Dotfile Restoration:");
        println!("  Attempted: {}", dotfiles.attempted_count);
        println!("  Successful: {}", dotfiles.success_count);
        println!("  Failed: {}", dotfiles.failed_count);
        println!("  Files backed up: {}", dotfiles.backed_up_files.len());
        println!("  Files skipped: {}", dotfiles.skipped_files.len());
        
        if !dotfiles.restored_files.is_empty() {
            println!("  Restored files:");
            for (i, file) in dotfiles.restored_files.iter().take(5).enumerate() {
                println!("    {}. {}", i + 1, file.display());
            }
            if dotfiles.restored_files.len() > 5 {
                println!("    ... and {} more", dotfiles.restored_files.len() - 5);
            }
        }
    }

    // Desktop restoration details
    if let Some(ref desktop) = restore_report.result.desktop {
        println!("\n🖥️  Desktop Restoration:");
        println!("  Desktop environment: {:?}", desktop.desktop_environment);
        println!("  Attempted: {}", desktop.attempted_count);
        println!("  Successful: {}", desktop.success_count);
        println!("  Failed: {}", desktop.failed_count);
        
        if !desktop.restored_settings.is_empty() {
            println!("  Restored settings:");
            for (i, setting) in desktop.restored_settings.iter().enumerate() {
                println!("    {}. {}", i + 1, setting);
            }
        }
    }

    // Vault restoration details
    if let Some(ref vault) = restore_report.result.vault {
        println!("\n🔐 Vault Restoration:");
        println!("  Attempted: {}", vault.attempted_count);
        println!("  Successful: {}", vault.success_count);
        println!("  Failed: {}", vault.failed_count);
        println!("  Secret types: {}", vault.secret_types.join(", "));
        
        if !vault.restored_secrets.is_empty() {
            println!("  Restored secrets:");
            for (i, secret) in vault.restored_secrets.iter().enumerate() {
                println!("    {}. {}", i + 1, secret);
            }
        }
    }

    // Display statistics
    println!("\n📈 Detailed Statistics:");
    println!("  Packages:");
    println!("    Total: {}", restore_report.statistics.packages.total_packages);
    println!("    By manager: {:?}", restore_report.statistics.packages.by_manager);
    
    println!("  Dotfiles:");
    println!("    Total: {}", restore_report.statistics.dotfiles.total_dotfiles);
    println!("    Files backed up: {}", restore_report.statistics.dotfiles.files_backed_up);
    println!("    Files overwritten: {}", restore_report.statistics.dotfiles.files_overwritten);
    
    println!("  Desktop:");
    println!("    Total settings: {}", restore_report.statistics.desktop.total_settings);
    println!("    Extensions installed: {}", restore_report.statistics.desktop.extensions_installed);
    println!("    Themes applied: {}", restore_report.statistics.desktop.themes_applied);
    
    println!("  Vault:");
    println!("    Total secrets: {}", restore_report.statistics.vault.total_secrets);
    println!("    By type: {:?}", restore_report.statistics.vault.by_type);
    
    println!("  Performance:");
    println!("    Total time: {} ms", restore_report.statistics.performance.total_time_ms);
    println!("    Peak memory: {} MB", restore_report.statistics.performance.peak_memory_mb);
    println!("    Disk space used: {} MB", restore_report.statistics.performance.disk_space_used_mb);

    // Display system information
    println!("\n💻 System Information:");
    println!("  OS: {}", restore_report.system_info.os);
    println!("  Architecture: {}", restore_report.system_info.architecture);
    println!("  Kernel: {}", restore_report.system_info.kernel_version);
    println!("  Desktop: {:?}", restore_report.system_info.desktop_environment);
    println!("  Available disk: {} GB", restore_report.system_info.available_disk_gb);
    println!("  Memory: {} GB", restore_report.system_info.memory_gb);
    println!("  CPU cores: {}", restore_report.system_info.cpu_cores);

    // Display validation results
    println!("\n✅ Validation Results:");
    println!("  Overall status: {:?}", restore_report.validation.overall);
    println!("  Packages: {} passed, {} failed, {} warnings", 
             restore_report.validation.packages.passed,
             restore_report.validation.packages.failed,
             restore_report.validation.packages.warnings);
    println!("  Dotfiles: {} passed, {} failed, {} warnings", 
             restore_report.validation.dotfiles.passed,
             restore_report.validation.dotfiles.failed,
             restore_report.validation.dotfiles.warnings);
    println!("  Desktop: {} passed, {} failed, {} warnings", 
             restore_report.validation.desktop.passed,
             restore_report.validation.desktop.failed,
             restore_report.validation.desktop.warnings);
    println!("  Vault: {} passed, {} failed, {} warnings", 
             restore_report.validation.vault.passed,
             restore_report.validation.vault.failed,
             restore_report.validation.vault.warnings);

    // Display recommendations
    if !restore_report.recommendations.is_empty() {
        println!("\n💡 Recommendations:");
        for (i, rec) in restore_report.recommendations.iter().enumerate() {
            println!("  {}. {}", i + 1, rec);
        }
    }

    // Display warnings and errors
    if !restore_report.result.warnings.is_empty() {
        println!("\n⚠️  Warnings:");
        for (i, warning) in restore_report.result.warnings.iter().take(5).enumerate() {
            println!("  {}. {}", i + 1, warning);
        }
        if restore_report.result.warnings.len() > 5 {
            println!("  ... and {} more", restore_report.result.warnings.len() - 5);
        }
    }

    if !restore_report.result.errors.is_empty() {
        println!("\n❌ Errors:");
        for (i, error) in restore_report.result.errors.iter().take(5).enumerate() {
            println!("  {}. {}", i + 1, error);
        }
        if restore_report.result.errors.len() > 5 {
            println!("  ... and {} more", restore_report.result.errors.len() - 5);
        }
    }

    // Demonstrate selective restore
    println!("\n🎯 Demonstrating Selective Restore:");
    let selective_options = RestoreOptions {
        restore_packages: true,
        restore_dotfiles: false,
        restore_desktop: true,
        restore_vault: false,
        selective_restore: true,
        restore_items: vec!["vim".to_string(), "git".to_string()],
        require_confirmation: false,
        dry_run: true, // Just demonstrate, don't actually restore
        ..Default::default()
    };

    println!("  Selective restore options:");
    println!("    Only packages: {}", selective_options.restore_packages);
    println!("    Only specific items: {:?}", selective_options.restore_items);
    println!("    Dry run: {}", selective_options.dry_run);

    match restore_manager.restore_from_snapshot(&snapshot_id, selective_options).await {
        Ok(report) => {
            println!("  ✅ Selective restore simulation completed");
            println!("  Would restore {} items", report.result.summary.total_items);
        }
        Err(e) => {
            println!("  ❌ Selective restore simulation failed: {}", e);
        }
    }

    // Demonstrate rollback capability
    println!("\n🔄 Rollback Capability:");
    if let Some(ref rollback) = restore_report.result.rollback_info {
        println!("  Rollback available: {}", rollback.available);
        println!("  Rollback point ID: {}", rollback.rollback_point_id);
        println!("  Affected files: {}", rollback.affected_files.len());
        println!("  Rollback duration: {} ms", rollback.duration_ms);
    } else {
        println!("  Rollback information not available");
    }

    println!("\n✨ System restoration demo completed!");
    println!("The system has been successfully restored from snapshot: {}", snapshot_id);

    Ok(())
}

/// Create a test snapshot for demonstration purposes
async fn create_test_snapshot(database: &Database) -> Result<String, Box<dyn std::error::Error>> {
    use uds_core::storage::models::{Snapshot, Package, TrackedFile};
    use chrono::Utc;
    
    let snapshot_id = uuid::Uuid::new_v4().to_string();
    
    // Create test snapshot
    let snapshot = Snapshot {
        id: snapshot_id.clone(),
        created_at: Utc::now(),
        description: "Test snapshot for restoration demo".to_string(),
        ubuntu_version: Some("22.04".to_string()),
        architecture: Some("x86_64".to_string()),
        total_packages: Some(5),
        total_files: Some(10),
        snapshot_size_bytes: Some(1024 * 1024), // 1MB
    };
    
    database.save_snapshot(&snapshot).await?;
    
    // Add test packages
    let test_packages = vec![
        Package {
            id: uuid::Uuid::new_v4().to_string(),
            snapshot_id: snapshot_id.clone(),
            name: "vim".to_string(),
            version: Some("2:8.2.3455-1ubuntu1".to_string()),
            package_manager: "apt".to_string(),
            source: None,
            size_bytes: Some(1024 * 1024),
            description: Some("Vi IMproved - enhanced vi editor".to_string()),
            dependencies: vec![],
            installed_at: Utc::now(),
        },
        Package {
            id: uuid::Uuid::new_v4().to_string(),
            snapshot_id: snapshot_id.clone(),
            name: "git".to_string(),
            version: Some("2.34.1-1ubuntu1".to_string()),
            package_manager: "apt".to_string(),
            source: None,
            size_bytes: Some(2 * 1024 * 1024),
            description: Some("fast, scalable, distributed revision control system".to_string()),
            dependencies: vec![],
            installed_at: Utc::now(),
        },
        Package {
            id: uuid::Uuid::new_v4().to_string(),
            snapshot_id: snapshot_id.clone(),
            name: "code".to_string(),
            version: Some("1.74.3".to_string()),
            package_manager: "snap".to_string(),
            source: None,
            size_bytes: Some(50 * 1024 * 1024),
            description: Some("Visual Studio Code".to_string()),
            dependencies: vec![],
            installed_at: Utc::now(),
        },
    ];
    
    for package in test_packages {
        database.save_package(&package).await?;
    }
    
    // Add test tracked files
    let test_files = vec![
        TrackedFile {
            id: uuid::Uuid::new_v4().to_string(),
            snapshot_id: snapshot_id.clone(),
            relative_path: ".bashrc".to_string(),
            absolute_path: "/home/user/.bashrc".to_string(),
            file_size: 4096,
            file_hash: Some("abc123".to_string()),
            mime_type: Some("text/plain".to_string()),
            is_symlink: false,
            permissions: 0o644,
            modified_time: Utc::now(),
            captured_at: Utc::now(),
        },
        TrackedFile {
            id: uuid::Uuid::new_v4().to_string(),
            snapshot_id: snapshot_id.clone(),
            relative_path: ".config/nvim/init.vim".to_string(),
            absolute_path: "/home/user/.config/nvim/init.vim".to_string(),
            file_size: 2048,
            file_hash: Some("def456".to_string()),
            mime_type: Some("text/plain".to_string()),
            is_symlink: false,
            permissions: 0o644,
            modified_time: Utc::now(),
            captured_at: Utc::now(),
        },
    ];
    
    for file in test_files {
        database.save_tracked_file(&file).await?;
    }
    
    println!("📝 Created test snapshot: {}", snapshot_id);
    
    Ok(snapshot_id)
}
