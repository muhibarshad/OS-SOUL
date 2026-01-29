//! Database demonstration example for UDS
//! 
//! This example shows how to use the SQLite database layer
//! for storing and retrieving UDS data.

use uds_core::storage::{Database, NewMachine, NewSnapshot, NewTrackedFile, NewPackage, NewSyncLog};
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create database instance
    let db = Database::new("sqlite:./uds_demo.db").await?;
    
    // Run migrations
    db.init().await?;

    println!("🚀 UDS Database Demo");
    println!("==================");

    // Register a machine
    let machine = NewMachine {
        machine_id: "demo-machine-001".to_string(),
        hostname: "ubuntu-desktop".to_string(),
        ubuntu_version: Some("22.04".to_string()),
        kernel_version: Some("5.15.0-91-generic".to_string()),
        architecture: Some("x86_64".to_string()),
        cpu_cores: Some(8),
        memory_mb: Some(16384),
        disk_gb: Some(512),
    };

    let registered_machine = db.register_machine(&machine).await?;
    println!("✅ Registered machine: {} ({})", registered_machine.hostname, registered_machine.machine_id);

    // Create a snapshot
    let snapshot = NewSnapshot {
        id: "snapshot-2024-01-15".to_string(),
        machine_id: "demo-machine-001".to_string(),
        ubuntu_version: Some("22.04".to_string()),
        kernel_version: Some("5.15.0-91-generic".to_string()),
        total_packages: Some(1250),
        snapshot_size_bytes: Some(2_147_483_648), // 2GB
        git_commit_hash: Some("a1b2c3d4e5f6".to_string()),
        tags: Some(vec!["backup".to_string(), "system".to_string()]),
        description: Some("System snapshot before major update".to_string()),
        is_encrypted: Some(false),
        compression_type: Some("gzip".to_string()),
    };

    let created_snapshot = db.create_snapshot(&snapshot).await?;
    println!("✅ Created snapshot: {} ({})", created_snapshot.id, created_snapshot.created_at);

    // Add tracked files
    let tracked_file = NewTrackedFile {
        snapshot_id: "snapshot-2024-01-15".to_string(),
        file_path: ".bashrc".to_string(),
        file_type: "file".to_string(),
        sha256_hash: Some("d41d8cd98f00b204e9800998ecf8427e".to_string()),
        size_bytes: Some(2048),
        last_modified: Some(chrono::Utc::now()),
        permissions: Some("644".to_string()),
        is_symlink: Some(false),
        symlink_target: None,
        is_binary: Some(false),
        mime_type: Some("text/plain".to_string()),
        is_encrypted: Some(false),
        priority: Some(100),
        tags: Some(vec!["config".to_string(), "shell".to_string()]),
    };

    let added_file = db.add_tracked_file(&tracked_file).await?;
    println!("✅ Added tracked file: {} ({} bytes)", added_file.file_path, added_file.size_bytes.unwrap_or(0));

    // Add packages
    let package = NewPackage {
        snapshot_id: "snapshot-2024-01-15".to_string(),
        package_name: "vim".to_string(),
        package_manager: "apt".to_string(),
        version: Some("2:8.2.3455-1ubuntu3".to_string()),
        architecture: Some("amd64".to_string()),
        is_manual: Some(true),
        is_auto_installed: Some(false),
        size_bytes: Some(3_145_728), // 3MB
        description: Some("Vi IMproved - enhanced vi editor".to_string()),
        maintainer: Some("Ubuntu Developers <ubuntu-devel-discuss@lists.ubuntu.com>".to_string()),
        homepage: Some("https://www.vim.org/".to_string()),
        dependencies: Some(vec!["libc6".to_string(), "python3".to_string()]),
        provides: Some(vec!["editor".to_string()]),
        category: Some("editors".to_string()),
        source: Some("vim".to_string()),
    };

    let added_package = db.add_package(&package).await?;
    println!("✅ Added package: {} ({})", added_package.package_name, added_package.version.unwrap_or_else(|| "unknown".to_string()));

    // Log sync action
    let sync_log = NewSyncLog {
        machine_id: Some("demo-machine-001".to_string()),
        snapshot_id: Some("snapshot-2024-01-15".to_string()),
        action: "create_snapshot".to_string(),
        status: "completed".to_string(),
        details: Some(serde_json::json!({
            "files_processed": 1250,
            "packages_captured": 1250,
            "compression_ratio": 0.65
        })),
        duration_ms: Some(45000), // 45 seconds
        error_message: None,
        files_processed: Some(1250),
        bytes_transferred: Some(2_147_483_648),
    };

    let logged_action = db.log_sync_action(&sync_log).await?;
    println!("✅ Logged sync action: {} - {}", logged_action.action, logged_action.status);

    // Get database statistics
    let stats = db.get_stats().await?;
    println!("\n📊 Database Statistics:");
    println!("  Total machines: {}", stats.total_machines);
    println!("  Total snapshots: {}", stats.total_snapshots);
    println!("  Total files: {}", stats.total_files);
    println!("  Total packages: {}", stats.total_packages);
    println!("  Total sync logs: {}", stats.total_sync_logs);
    println!("  Total storage: {} bytes", stats.total_storage_bytes);

    // List snapshots
    let snapshots = db.list_snapshots(None).await?;
    println!("\n📸 Snapshots:");
    for snapshot in snapshots {
        println!("  - {} ({}): {} packages, {} bytes", 
                 snapshot.id, 
                 snapshot.created_at.format("%Y-%m-%d %H:%M:%S"),
                 snapshot.total_packages.unwrap_or(0),
                 snapshot.snapshot_size_bytes.unwrap_or(0)
        );
    }

    // Get tracked files for the snapshot
    let files = db.get_tracked_files("snapshot-2024-01-15").await?;
    println!("\n📁 Tracked Files:");
    for file in files {
        println!("  - {} ({}): {} bytes, {}", 
                 file.file_path,
                 file.file_type,
                 file.size_bytes.unwrap_or(0),
                 file.permissions.unwrap_or_else(|| "unknown".to_string())
        );
    }

    // Get packages for the snapshot
    let packages = db.get_packages("snapshot-2024-01-15").await?;
    println!("\n📦 Packages:");
    for package in packages {
        println!("  - {} ({}): {} ({})", 
                 package.package_name,
                 package.package_manager,
                 package.version.unwrap_or_else(|| "unknown".to_string()),
                 package.architecture.unwrap_or_else(|| "unknown".to_string())
        );
    }

    // Get sync logs
    let logs = db.get_sync_logs(None).await?;
    println!("\n📝 Recent Sync Logs:");
    for log in logs {
        println!("  - {} {}: {} - {} ({} ms)", 
                 log.timestamp.format("%Y-%m-%d %H:%M:%S"),
                 log.action,
                 log.status,
                 log.duration_ms.unwrap_or(0)
        );
    }

    println!("\n✨ Database demo completed successfully!");
    
    // Close database connection
    db.close().await?;
    
    Ok(())
}
