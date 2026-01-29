//! Intelligent change detection demonstration example for UDS
//! 
//! This example shows how to use the change detection and Git integration
//! to track file modifications, compare snapshots, and perform Git operations.

use uds_core::sync::{SyncManager, SyncOptions};
use uds_core::config::UdsConfig;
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

    println!("🔄 UDS Intelligent Change Detection Demo");
    println!("======================================");

    // Create sync manager
    let sync = SyncManager::new(config)?;

    // Initialize Git repository if needed
    if !sync.soul_dir().exists() {
        println!("\n🔧 Initializing Git repository...");
        sync.git_sync().init().await?;
        println!("✅ Git repository initialized");
    }

    // Get current Git status
    let status = sync.git_sync().get_status().await?;
    println!("\n📊 Current Git Status:");
    println!("  Branch: {}", sync.git_sync().current_branch().await?);
    println!("  Clean: {}", status.is_clean);
    println!("  Added: {}", status.added.len());
    println!("  Modified: {}", status.modified.len());
    println!("  Untracked: {}", status.untracked.len());

    // Create some test files for demonstration
    let soul_dir = sync.soul_dir();
    tokio::fs::create_dir_all(soul_dir).await?;

    let test_file1 = soul_dir.join("test1.txt");
    let test_file2 = soul_dir.join("test2.txt");
    let test_file3 = soul_dir.join("test3.txt");

    // Create initial files
    tokio::fs::write(&test_file1, "Initial content 1").await?;
    tokio::fs::write(&test_file2, "Initial content 2").await?;
    tokio::fs::write(&test_file3, "Initial content 3").await?;

    println!("\n📝 Created test files for demonstration");

    // Detect changes
    println!("\n🔍 Detecting changes...");
    let changes = sync.change_detector().detect_changes("snapshot1").await?;

    println!("\n📊 Change Detection Results:");
    println!("  Added files: {}", changes.added.len());
    println!("  Modified files: {}", changes.modified.len());
    println!("  Deleted files: {}", changes.deleted.len());
    println!("  Total size: {} bytes", changes.total_size_bytes);
    println!("  Duration: {} ms", changes.duration_ms);

    // Show detailed changes
    if !changes.added.is_empty() {
        println!("\n➕ Added Files:");
        for (i, change) in changes.added.iter().take(5).enumerate() {
            println!("  {}. {} ({} bytes)", i + 1, change.relative_path, change.size_bytes);
            println!("     Hash: {}...", &change.current_hash[..16]);
            println!("     Modified: {}", change.modified_time.format("%Y-%m-%d %H:%M:%S"));
        }
        if changes.added.len() > 5 {
            println!("  ... and {} more", changes.added.len() - 5);
        }
    }

    // Stage and commit changes
    println!("\n🔧 Staging and committing changes...");
    for change in &changes.added {
        sync.git_sync().add_file(&change.relative_path).await?;
    }

    let commit_hash = sync.git_sync().commit("Initial test commit").await?;
    if let Some(hash) = commit_hash {
        println!("✅ Committed with hash: {}", hash);
    }

    // Modify some files
    tokio::fs::write(&test_file1, "Modified content 1").await?;
    tokio::fs::write(&test_file2, "Modified content 2").await?;

    // Create a new file
    let test_file4 = soul_dir.join("test4.txt");
    tokio::fs::write(&test_file4, "New content 4").await?;

    // Delete a file
    tokio::fs::remove_file(&test_file3).await?;

    println!("\n📝 Modified files for second snapshot");

    // Detect changes again
    let changes2 = sync.change_detector().detect_changes("snapshot2").await?;

    println!("\n📊 Second Change Detection Results:");
    println!("  Added files: {}", changes2.added.len());
    println!("  Modified files: {}", changes2.modified.len());
    println!("  Deleted files: {}", changes2.deleted.len());

    // Generate diff between snapshots
    println!("\n🔄 Generating diff between snapshots...");
    let diff = sync.change_detector().generate_diff("snapshot1", "snapshot2").await?;

    println!("\n📊 Diff Results:");
    println!("  Files added: {}", diff.added.len());
    println!("  Files modified: {}", diff.modified.len());
    println!("  Files deleted: {}", diff.deleted.len());
    println!("  Lines added: {}", diff.lines_added);
    println!("  Lines removed: {}", diff.lines_removed);
    println!("  Duration: {} ms", diff.duration_ms);

    // Show diff details
    if !diff.modified.is_empty() {
        println!("\n📝 Modified Files:");
        for change in &diff.modified {
            println!("  {} - {}", change.relative_path, format!("{:?}", change.change_type));
        }
    }

    // Stage and commit second changes
    println!("\n🔧 Staging and committing second changes...");
    for change in &changes2.added {
        sync.git_sync().add_file(&change.relative_path).await?;
    }
    for change in &changes2.modified {
        sync.git_sync().add_file(&change.relative_path).await?;
    }
    for change in &changes2.deleted {
        sync.git_sync().remove_file(&change.relative_path).await?;
    }

    let commit_hash2 = sync.git_sync().commit("Second test commit").await?;
    if let Some(hash) = commit_hash2 {
        println!("✅ Committed with hash: {}", hash);
    }

    // Get commit history
    println!("\n📚 Commit History:");
    let history = sync.git_sync().get_history(Some(5)).await?;
    for (i, commit) in history.iter().enumerate() {
        println!("  {}. {} - {} ({})", 
                 i + 1, 
                 &commit.hash[..8], 
                 commit.message, 
                 commit.timestamp.format("%Y-%m-%d %H:%M:%S"));
    }

    // Demonstrate sync options
    println!("\n⚙️  Sync Options Demonstration:");
    let sync_options = SyncOptions {
        auto_commit: true,
        auto_push: false,
        auto_pull: true,
        commit_message_template: "UDS sync: {timestamp} - {changes_count} changes".to_string(),
        branch: "main".to_string(),
        remote_name: "origin".to_string(),
        include_untracked: true,
        max_file_size: 5 * 1024 * 1024, // 5MB
        dry_run: false,
        ..Default::default()
    };

    println!("  Auto-commit: {}", sync_options.auto_commit);
    println!("  Auto-push: {}", sync_options.auto_push);
    println!("  Auto-pull: {}", sync_options.auto_pull);
    println!("  Branch: {}", sync_options.branch);
    println!("  Max file size: {} MB", sync_options.max_file_size / (1024 * 1024));

    // Perform a full sync operation
    println!("\n🔄 Performing full sync operation...");
    let sync_result = sync.sync_all(sync_options).await?;

    println!("\n📊 Sync Results:");
    println!("  Sync ID: {}", sync_result.sync_id);
    println!("  Duration: {} seconds", sync_result.duration_seconds);
    println!("  Files synced: {}", sync_result.synced_files.len());
    println!("  Warnings: {}", sync_result.warnings.len());
    println!("  Errors: {}", sync_result.errors.len());

    if let Some(git_result) = &sync_result.git {
        println!("  Git success: {}", git_result.success);
        println!("  Commits pushed: {}", git_result.commits_pushed);
        if let Some(hash) = &git_result.commit_hash {
            println!("  Latest commit: {}", hash);
        }
    }

    // Show final status
    let final_status = sync.git_sync().get_status().await?;
    println!("\n📊 Final Git Status:");
    println!("  Branch: {}", sync.git_sync().current_branch().await?);
    println!("  Clean: {}", final_status.is_clean);
    println!("  Total commits: {}", history.len());

    // Demonstrate large file handling
    println!("\n📦 Large File Handling:");
    println!("  Files larger than 5MB are skipped by default");
    println!("  Git LFS integration can be added for large files");
    println!("  Hash comparison skips unchanged files for efficiency");

    // Show smart sync strategy
    println!("\n🧠 Smart Sync Strategy:");
    println!("  ✅ Skip unchanged files (hash comparison)");
    println!("  ✅ Batch Git operations");
    println!("  ✅ Handle large files (>5MB threshold)");
    println!("  ✅ Conflict resolution");
    println!("  ✅ Parallel processing where possible");

    println!("\n✨ Intelligent change detection demo completed!");
    println!("All changes have been tracked and committed to Git.");

    Ok(())
}
