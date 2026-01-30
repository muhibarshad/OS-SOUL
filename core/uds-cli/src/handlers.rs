//! Command handlers for UDS CLI
//! 
//! This module contains all the command handler functions for the UDS CLI.

use anyhow::{Result, Context};
use std::path::PathBuf;
use std::collections::HashMap;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use dialoguer::{Confirm, Input, Select};
use comfy_table::Table;

use crate::{Shell, DaemonAction, VaultAction};
use uds_core::{
    config::UdsConfig,
    storage::Database,
    capture::{PackageCapture, DotfileCapture, DesktopCapture, VaultCapture},
    restore::{RestoreManager, RestoreOptions},
    sync::{SyncManager, SyncOptions},
};

/// Handle initialization command
pub async fn handle_init(
    config: UdsConfig,
    database: Database,
    remote: Option<String>,
    non_interactive: bool,
) -> Result<()> {
    println!("🚀 {} UDS Initialization", "Initializing".bright_green());
    
    // Create data directory
    let pb = ProgressBar::new(3);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
        .unwrap()
        .progress_chars("#>-"));
    
    pb.set_message("Creating data directory...");
    tokio::fs::create_dir_all(&config.data_directory).await?;
    pb.inc(1);
    
    // Initialize database
    pb.set_message("Initializing database...");
    // Database is already initialized when created
    pb.inc(1);
    
    // Initialize Git repository
    pb.set_message("Initializing Git repository...");
    let soul_dir = config.data_directory.join("soul");
    tokio::fs::create_dir_all(&soul_dir).await?;
    
    if !soul_dir.join(".git").exists() {
        let output = tokio::process::Command::new("git")
            .args(["init"])
            .current_dir(&soul_dir)
            .output()
            .await?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!("Failed to initialize Git repository"));
        }
        
        // Add remote if specified
        if let Some(remote_url) = remote {
            let output = tokio::process::Command::new("git")
                .args(["remote", "add", "origin", &remote_url])
                .current_dir(&soul_dir)
                .output()
                .await?;
            
            if !output.status.success() {
                println!("⚠️  Warning: Failed to add remote repository");
            }
        }
    }
    
    pb.inc(1);
    pb.finish();
    
    // Create initial README
    let readme_content = format!(
        "# UDS Soul Directory\n\n\
        This directory contains your Ubuntu system state.\n\n\
        Created: {}\n\
        UDS Version: {}\n",
        chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
        env!("CARGO_PKG_VERSION")
    );
    
    tokio::fs::write(soul_dir.join("README.md"), readme_content).await?;
    
    // Show success message
    println!();
    println!("✅ {} UDS has been successfully initialized!", "Success".bright_green());
    println!();
    println!("📁 Data directory: {}", config.data_directory.display());
    println!("📋 Git repository: {}", soul_dir.display());
    
    if !non_interactive {
        println!();
        println!("💡 Next steps:");
        println!("  1. Run 'uds snap' to capture your current system state");
        println!("  2. Run 'uds sync' to synchronize with remote (if configured)");
        println!("  3. Run 'uds ui' to open the web dashboard");
    }
    
    Ok(())
}

/// Handle snapshot command
pub async fn handle_snap(
    config: UdsConfig,
    database: Database,
    message: Option<String>,
    packages: bool,
    dotfiles: bool,
    desktop: bool,
    vault: bool,
    name: Option<String>,
) -> Result<()> {
    println!("📸 {} System Snapshot", "Capturing".bright_blue());
    
    let snapshot_id = name.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let snapshot_message = message.unwrap_or_else(|| format!("Snapshot created on {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S")));
    
    // Create progress bar
    let pb = ProgressBar::new(100);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")
        .unwrap()
        .progress_chars("#>-"));
    
    let mut results = HashMap::new();
    
    // Capture packages
    if packages || (!packages && !dotfiles && !desktop && !vault) {
        pb.set_message("Capturing packages...");
        pb.set_position(0);
        
        let package_capture = PackageCapture::new(config.clone());
        let packages_result = package_capture.capture_all().await?;
        
        results.insert("packages", packages_result.packages.len());
        pb.set_position(25);
    }
    
    // Capture dotfiles
    if dotfiles || (!packages && !dotfiles && !desktop && !vault) {
        pb.set_message("Capturing dotfiles...");
        pb.set_position(25);
        
        let dotfile_capture = DotfileCapture::new(config.clone());
        let dotfiles_result = dotfile_capture.capture_all().await?;
        
        results.insert("dotfiles", dotfiles_result.files.len());
        pb.set_position(50);
    }
    
    // Capture desktop settings
    if desktop || (!packages && !dotfiles && !desktop && !vault) {
        pb.set_message("Capturing desktop settings...");
        pb.set_position(50);
        
        let desktop_capture = DesktopCapture::new(config.clone());
        let desktop_result = desktop_capture.capture_all().await?;
        
        results.insert("desktop", 1); // Desktop result is a single object
        pb.set_position(75);
    }
    
    // Capture vault
    if vault || (!packages && !dotfiles && !desktop && !vault) {
        pb.set_message("Capturing encrypted vault...");
        pb.set_position(75);
        
        let vault_capture = VaultCapture::new(config.clone());
        let vault_result = vault_capture.capture_all().await?;
        
        results.insert("vault", vault_result.secrets.len());
        pb.set_position(100);
    }
    
    pb.finish();
    
    // Create snapshot record
    let snapshot = uds_core::storage::models::Snapshot {
        id: snapshot_id.clone(),
        created_at: chrono::Utc::now(),
        description: snapshot_message,
        ubuntu_version: Some(get_ubuntu_version().await?),
        architecture: Some(std::env::consts::ARCH.to_string()),
        total_packages: results.get("packages").copied(),
        total_files: results.get("dotfiles").copied(),
        snapshot_size_bytes: Some(calculate_snapshot_size(&config).await?),
    };
    
    database.save_snapshot(&snapshot).await?;
    
    // Display results
    println!();
    println!("✅ {} Snapshot created successfully!", "Success".bright_green());
    println!();
    
    let mut table = Table::new();
    table.set_header(vec!["Component", "Items Captured"]);
    
    for (component, count) in results {
        table.add_row(vec![component, count.to_string()]);
    }
    
    println!("{}", table);
    println!();
    println!("📋 Snapshot ID: {}", snapshot_id.bright_yellow());
    println!("📅 Created: {}", snapshot.created_at.format("%Y-%m-%d %H:%M:%S"));
    println!("💾 Size: {} MB", snapshot.snapshot_size_bytes.unwrap_or(0) / (1024 * 1024));
    
    Ok(())
}

/// Handle restore command
pub async fn handle_restore(
    config: UdsConfig,
    database: Database,
    snapshot_id: Option<String>,
    latest: bool,
    packages: bool,
    dotfiles: bool,
    desktop: bool,
    vault: bool,
    overwrite: bool,
    yes: bool,
    selective: bool,
) -> Result<()> {
    println!("🔄 {} System Restore", "Restoring".bright_magenta());
    
    // Determine which snapshot to restore
    let snapshot_id = if latest {
        let snapshots = database.list_snapshots().await?;
        snapshots.first()
            .ok_or_else(|| anyhow::anyhow!("No snapshots found"))?
            .id.clone()
    } else {
        snapshot_id.ok_or_else(|| anyhow::anyhow!("Snapshot ID required or use --latest"))?
    };
    
    // Get snapshot details
    let snapshot = database.get_snapshot(&snapshot_id).await
        .context("Snapshot not found")?;
    
    // Show snapshot information
    println!();
    println!("📋 {} Snapshot Information", "Selected".bright_cyan());
    println!("  ID: {}", snapshot.id.bright_yellow());
    println!("  Created: {}", snapshot.created_at.format("%Y-%m-%d %H:%M:%S"));
    println!("  Description: {}", snapshot.description);
    println!("  Ubuntu: {}", snapshot.ubuntu_version.unwrap_or("Unknown".to_string()));
    println!("  Architecture: {}", snapshot.architecture.unwrap_or("Unknown".to_string()));
    println!();
    
    // Confirmation prompt
    if !yes {
        let confirm = Confirm::new()
            .with_prompt("Do you want to proceed with the restore?")
            .default(false)
            .interact()?;
        
        if !confirm {
            println!("❌ Restore cancelled by user.");
            return Ok(());
        }
    }
    
    // Configure restore options
    let restore_options = RestoreOptions {
        restore_packages: packages || (!packages && !dotfiles && !desktop && !vault),
        restore_dotfiles: dotfiles || (!packages && !dotfiles && !desktop && !vault),
        restore_desktop: desktop || (!packages && !dotfiles && !desktop && !vault),
        restore_vault: vault || (!packages && !dotfiles && !desktop && !vault),
        overwrite_existing: overwrite,
        create_backups: true,
        require_confirmation: false, // Already confirmed
        dry_run: config.dry_run,
        selective_restore: selective,
        ..Default::default()
    };
    
    // Perform restore
    let mut restore_manager = RestoreManager::new(config, database)?;
    let restore_report = restore_manager.restore_from_snapshot(&snapshot_id, restore_options).await?;
    
    // Display results
    println!();
    println!("✅ {} Restore completed!", "Success".bright_green());
    println!();
    
    // Create results table
    let mut table = Table::new();
    table.set_header(vec!["Component", "Status", "Items"]);
    
    if let Some(ref packages) = restore_report.result.packages {
        let status = if packages.failed_count == 0 { "✅ Success" } else { "⚠️  Partial" };
        table.add_row(vec!["Packages", status, &format!("{}/{}", packages.success_count, packages.attempted_count)]);
    }
    
    if let Some(ref dotfiles) = restore_report.result.dotfiles {
        let status = if dotfiles.failed_count == 0 { "✅ Success" } else { "⚠️  Partial" };
        table.add_row(vec!["Dotfiles", status, &format!("{}/{}", dotfiles.success_count, dotfiles.attempted_count)]);
    }
    
    if let Some(ref desktop) = restore_report.result.desktop {
        let status = if desktop.failed_count == 0 { "✅ Success" } else { "⚠️  Partial" };
        table.add_row(vec!["Desktop", status, &format!("{}/{}", desktop.success_count, desktop.attempted_count)]);
    }
    
    if let Some(ref vault) = restore_report.result.vault {
        let status = if vault.failed_count == 0 { "✅ Success" } else { "⚠️  Partial" };
        table.add_row(vec!["Vault", status, &format!("{}/{}", vault.success_count, vault.attempted_count)]);
    }
    
    println!("{}", table);
    println!();
    
    // Show recommendations
    if !restore_report.recommendations.is_empty() {
        println!("💡 Recommendations:");
        for (i, rec) in restore_report.recommendations.iter().enumerate() {
            println!("  {}. {}", i + 1, rec);
        }
        println!();
    }
    
    println!("🎉 System restore completed in {} seconds!", restore_report.result.duration_seconds);
    
    Ok(())
}

/// Handle sync command
pub async fn handle_sync(
    config: UdsConfig,
    database: Database,
    pull: bool,
    push: bool,
    force: bool,
    skip_packages: bool,
) -> Result<()> {
    println!("🔄 {} Synchronization", "Starting".bright_blue());
    
    let sync_options = SyncOptions {
        auto_pull: pull || (!pull && !push),
        auto_push: push || (!pull && !push),
        force_sync: force,
        skip_package_sync: skip_packages,
        dry_run: config.dry_run,
        ..Default::default()
    };
    
    let mut sync_manager = SyncManager::new(config, database)?;
    let sync_result = sync_manager.sync_all(sync_options).await?;
    
    // Display results
    println!();
    println!("✅ {} Sync completed!", "Success".bright_green());
    println!();
    
    let mut table = Table::new();
    table.set_header(vec!["Metric", "Value"]);
    
    table.add_row(vec!["Files synced", &sync_result.synced_files.len().to_string()]);
    table.add_row(vec!["Duration", &format!("{} seconds", sync_result.duration_seconds)]);
    table.add_row(vec!["Warnings", &sync_result.warnings.len().to_string()]);
    table.add_row(vec!["Errors", &sync_result.errors.len().to_string()]);
    
    if let Some(ref git_result) = sync_result.git {
        table.add_row(vec!["Git status", if git_result.success { "Success" } else { "Failed" }]);
        table.add_row(vec!["Commits pushed", &git_result.commits_pushed.to_string()]);
    }
    
    println!("{}", table);
    
    Ok(())
}

/// Handle list command
pub async fn handle_list(
    config: UdsConfig,
    database: Database,
    detailed: bool,
    date: Option<String>,
    limit: Option<usize>,
) -> Result<()> {
    println!("📋 {} Snapshots", "Listing".bright_cyan());
    
    let mut snapshots = database.list_snapshots().await?;
    
    // Filter by date if specified
    if let Some(filter_date) = date {
        snapshots.retain(|s| {
            s.created_at.format("%Y-%m-%d").to_string() == filter_date
        });
    }
    
    // Apply limit if specified
    if let Some(limit) = limit {
        snapshots.truncate(limit);
    }
    
    if snapshots.is_empty() {
        println!("📭 No snapshots found.");
        return Ok(());
    }
    
    // Create table
    let mut table = Table::new();
    
    if detailed {
        table.set_header(vec![
            "ID", "Created", "Description", "Ubuntu", "Packages", "Files", "Size (MB)"
        ]);
        
        for snapshot in snapshots {
            table.add_row(vec![
                &snapshot.id[..8], // Short ID
                &snapshot.created_at.format("%Y-%m-%d %H:%M").to_string(),
                &snapshot.description,
                &snapshot.ubuntu_version.unwrap_or("Unknown".to_string()),
                &snapshot.total_packages.unwrap_or(0).to_string(),
                &snapshot.total_files.unwrap_or(0).to_string(),
                &(snapshot.snapshot_size_bytes.unwrap_or(0) / (1024 * 1024)).to_string(),
            ]);
        }
    } else {
        table.set_header(vec!["ID", "Created", "Description"]);
        
        for snapshot in snapshots {
            table.add_row(vec![
                &snapshot.id[..8], // Short ID
                &snapshot.created_at.format("%Y-%m-%d %H:%M").to_string(),
                &snapshot.description,
            ]);
        }
    }
    
    println!("{}", table);
    
    Ok(())
}

/// Handle diff command
pub async fn handle_diff(
    config: UdsConfig,
    database: Database,
    snapshot1: String,
    snapshot2: String,
    detailed: bool,
    output: Option<PathBuf>,
) -> Result<()> {
    println!("🔍 {} Comparing snapshots", "Analyzing".bright_yellow());
    
    // Get snapshots
    let snap1 = database.get_snapshot(&snapshot1).await
        .context("First snapshot not found")?;
    let snap2 = database.get_snapshot(&snapshot2).await
        .context("Second snapshot not found")?;
    
    println!();
    println!("📋 Comparing:");
    println!("  {} ({})", snapshot1.bright_yellow(), snap1.created_at.format("%Y-%m-%d %H:%M"));
    println!("  {} ({})", snapshot2.bright_yellow(), snap2.created_at.format("%Y-%m-%d %H:%M"));
    println!();
    
    // Generate diff
    let sync_manager = SyncManager::new(config, database)?;
    let change_detector = sync_manager.change_detector();
    let diff = change_detector.generate_diff(&snapshot1, &snapshot2).await?;
    
    // Display diff
    let mut table = Table::new();
    table.set_header(vec!["Change Type", "Count"]);
    
    table.add_row(vec!["Files added", &diff.added.len().to_string()]);
    table.add_row(vec!["Files modified", &diff.modified.len().to_string()]);
    table.add_row(vec!["Files deleted", &diff.deleted.len().to_string()]);
    table.add_row(vec!["Lines added", &diff.lines_added.to_string()]);
    table.add_row(vec!["Lines removed", &diff.lines_removed.to_string()]);
    
    println!("{}", table);
    
    if detailed && (!diff.added.is_empty() || !diff.modified.is_empty() || !diff.deleted.is_empty()) {
        println!();
        println!("📝 Detailed changes:");
        
        if !diff.added.is_empty() {
            println!("\n➕ Added files:");
            for change in diff.added.iter().take(10) {
                println!("  {}", change.relative_path.green());
            }
            if diff.added.len() > 10 {
                println!("  ... and {} more", diff.added.len() - 10);
            }
        }
        
        if !diff.modified.is_empty() {
            println!("\n📝 Modified files:");
            for change in diff.modified.iter().take(10) {
                println!("  {}", change.relative_path.yellow());
            }
            if diff.modified.len() > 10 {
                println!("  ... and {} more", diff.modified.len() - 10);
            }
        }
        
        if !diff.deleted.is_empty() {
            println!("\n❌ Deleted files:");
            for change in diff.deleted.iter().take(10) {
                println!("  {}", change.relative_path.red());
            }
            if diff.deleted.len() > 10 {
                println!("  ... and {} more", diff.deleted.len() - 10);
            }
        }
    }
    
    // Export to file if requested
    if let Some(output_path) = output {
        let diff_content = format!(
            "UDS Snapshot Diff\n\
             =================\n\
             Snapshot 1: {} ({})\n\
             Snapshot 2: {} ({})\n\
             \n\
             Files added: {}\n\
             Files modified: {}\n\
             Files deleted: {}\n\
             Lines added: {}\n\
             Lines removed: {}\n\
             \n\
             Generated: {}\n",
            snapshot1,
            snap1.created_at.format("%Y-%m-%d %H:%M:%S"),
            snapshot2,
            snap2.created_at.format("%Y-%m-%d %H:%M:%S"),
            diff.added.len(),
            diff.modified.len(),
            diff.deleted.len(),
            diff.lines_added,
            diff.lines_removed,
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S")
        );
        
        tokio::fs::write(&output_path, diff_content).await?;
        println!();
        println!("💾 Diff exported to: {}", output_path.display());
    }
    
    Ok(())
}

/// Handle status command
pub async fn handle_status(
    config: UdsConfig,
    database: Database,
    git: bool,
    packages: bool,
    files: bool,
) -> Result<()> {
    println!("📊 {} System Status", "Checking".bright_green());
    
    // General status
    let snapshots = database.list_snapshots().await?;
    let soul_dir = config.data_directory.join("soul");
    
    let mut table = Table::new();
    table.set_header(vec!["Component", "Status"]);
    
    table.add_row(vec!["Data directory", 
        if config.data_directory.exists() { "✅ Exists" } else { "❌ Missing" }]);
    table.add_row(vec!["Git repository", 
        if soul_dir.join(".git").exists() { "✅ Initialized" } else { "❌ Not initialized" }]);
    table.add_row(vec!["Snapshots", &snapshots.len().to_string()]);
    
    println!("{}", table);
    
    // Git status
    if git || (!git && !packages && !files) {
        println!();
        println!("🔄 Git Status:");
        
        if soul_dir.join(".git").exists() {
            let output = tokio::process::Command::new("git")
                .args(["status", "--porcelain"])
                .current_dir(&soul_dir)
                .output()
                .await?;
            
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.trim().is_empty() {
                println!("  ✅ Working directory clean");
            } else {
                println!("  ⚠️  Uncommitted changes:");
                for line in stdout.lines() {
                    println!("    {}", line);
                }
            }
        } else {
            println!("  ❌ Git repository not initialized");
        }
    }
    
    // Package status
    if packages || (!git && !packages && !files) {
        println!();
        println!("📦 Package Status:");
        
        // Get current system info
        let ubuntu_version = get_ubuntu_version().await?;
        let architecture = std::env::consts::ARCH;
        
        println!("  Ubuntu: {}", ubuntu_version);
        println!("  Architecture: {}", architecture);
        
        // Compare with latest snapshot if available
        if let Some(latest_snapshot) = snapshots.first() {
            if let Some(snapshot_ubuntu) = &latest_snapshot.ubuntu_version {
                if snapshot_ubuntu != &ubuntu_version {
                    println!("  ⚠️  Ubuntu version differs from latest snapshot");
                }
            }
            
            if let Some(snapshot_arch) = &latest_snapshot.architecture {
                if snapshot_arch != architecture {
                    println!("  ⚠️  Architecture differs from latest snapshot");
                }
            }
        }
    }
    
    // File tracking status
    if files || (!git && !packages && !files) {
        println!();
        println!("📁 File Tracking Status:");
        
        let tracked_files = database.get_tracked_files(&snapshots.first().unwrap().id).await.unwrap_or_default();
        println!("  Tracked files: {}", tracked_files.len());
        
        if !tracked_files.is_empty() {
            let mut total_size = 0;
            for file in &tracked_files {
                total_size += file.file_size;
            }
            println!("  Total size: {} MB", total_size / (1024 * 1024));
        }
    }
    
    Ok(())
}

/// Handle daemon commands
pub async fn handle_daemon(action: DaemonAction) -> Result<()> {
    match action {
        DaemonAction::Start { background, port } => {
            println!("🚀 {} UDS Daemon", "Starting".bright_green());
            if background {
                println!("  Running in background on port {}", port);
                // TODO: Implement daemon start
            } else {
                println!("  Running on port {}", port);
                // TODO: Implement daemon start
            }
        }
        DaemonAction::Stop => {
            println!("🛑 {} UDS Daemon", "Stopping".bright_red());
            // TODO: Implement daemon stop
        }
        DaemonAction::Restart => {
            println!("🔄 {} UDS Daemon", "Restarting".bright_yellow());
            // TODO: Implement daemon restart
        }
        DaemonAction::Status => {
            println!("📊 {} UDS Daemon", "Checking".bright_blue());
            // TODO: Implement daemon status check
        }
        DaemonAction::Logs { lines, follow } => {
            println!("📋 {} Daemon Logs", "Showing".bright_cyan());
            // TODO: Implement log viewing
        }
    }
    
    Ok(())
}

/// Handle UI command
pub async fn handle_ui(config: UdsConfig, port: u16, open: bool) -> Result<()> {
    println!("🌐 {} Web Dashboard", "Starting".bright_blue());
    println!("  Port: {}", port);
    
    if open {
        println!("  🌍 Opening browser...");
        if let Err(e) = webbrowser::open(&format!("http://localhost:{}", port)) {
            println!("  ⚠️  Failed to open browser: {}", e);
        }
    }
    
    // TODO: Implement web dashboard
    println!("  📱 Dashboard would be available at http://localhost:{}", port);
    
    Ok(())
}

/// Handle vault commands
pub async fn handle_vault(config: UdsConfig, database: Database, action: VaultAction) -> Result<()> {
    match action {
        VaultAction::Init { password } => {
            println!("🔐 {} Vault", "Initializing".bright_magenta());
            // TODO: Implement vault initialization
        }
        VaultAction::Capture { ssh, gpg, aws, docker } => {
            println!("🔒 {} Secrets to Vault", "Capturing".bright_magenta());
            // TODO: Implement vault capture
        }
        VaultAction::Restore { password, to } => {
            println!("🔓 {} Secrets from Vault", "Restoring".bright_magenta());
            // TODO: Implement vault restore
        }
        VaultAction::Status => {
            println!("📊 {} Vault Status", "Checking".bright_magenta());
            // TODO: Implement vault status
        }
        VaultAction::ChangePassword => {
            println!("🔑 {} Vault Password", "Changing".bright_magenta());
            // TODO: Implement password change
        }
    }
    
    Ok(())
}

/// Handle track command
pub async fn handle_track(
    config: UdsConfig,
    database: Database,
    path: PathBuf,
    recursive: bool,
    tag: Option<String>,
) -> Result<()> {
    println!("📁 {} Path", "Tracking".bright_cyan());
    println!("  Path: {}", path.display());
    println!("  Recursive: {}", recursive);
    
    if let Some(tag) = tag {
        println!("  Tag: {}", tag);
    }
    
    // TODO: Implement path tracking
    println!("  ✅ Path tracking would be implemented here");
    
    Ok(())
}

/// Handle doctor command
pub async fn handle_doctor(
    config: UdsConfig,
    database: Database,
    fix: bool,
    component: Option<String>,
) -> Result<()> {
    println!("🩺 {} System Diagnostics", "Running".bright_yellow());
    
    if let Some(comp) = component {
        println!("  Checking component: {}", comp);
    } else {
        println!("  Checking all components");
    }
    
    println!("  Auto-fix: {}", fix);
    
    // TODO: Implement diagnostics
    println!("  ✅ Diagnostics would be implemented here");
    
    Ok(())
}

/// Handle shell completions
pub fn handle_completions(shell: Shell) -> Result<()> {
    use clap_complete::{generate, Generator, Shell as ClapShell};
    
    let mut cmd = crate::Cli::command();
    let shell_name = match shell {
        Shell::Bash => ClapShell::Bash,
        Shell::Zsh => ClapShell::Zsh,
        Shell::Fish => ClapShell::Fish,
        Shell::PowerShell => ClapShell::PowerShell,
    };
    
    generate(shell_name, &mut cmd, "uds", &mut std::io::stdout());
    
    println!();
    println!("💡 To enable completions:");
    match shell {
        Shell::Bash => {
            println!("  echo 'eval \"$(uds completions bash)\"' >> ~/.bashrc");
            println!("  source ~/.bashrc");
        }
        Shell::Zsh => {
            println!("  echo 'eval \"$(uds completions zsh)\"' >> ~/.zshrc");
            println!("  source ~/.zshrc");
        }
        Shell::Fish => {
            println!("  uds completions fish > ~/.config/fish/completions/uds.fish");
        }
        Shell::PowerShell => {
            println!("  Add to PowerShell profile:");
            println!("  Invoke-Expression -Command (uds completions powershell)");
        }
    }
    
    Ok(())
}

/// Get Ubuntu version
async fn get_ubuntu_version() -> Result<String> {
    let output = tokio::process::Command::new("lsb_release")
        .args(["-rs"])
        .output()
        .await?;
    
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Calculate snapshot size
async fn calculate_snapshot_size(config: &UdsConfig) -> Result<u64> {
    let soul_dir = &config.data_directory.join("soul");
    
    let output = tokio::process::Command::new("du")
        .args(["-sb", soul_dir])
        .output()
        .await?;
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    if let Some(first_line) = stdout.lines().next() {
        if let Some(size) = first_line.split_whitespace().next() {
            return Ok(size.parse::<u64>().unwrap_or(0));
        }
    }
    
    Ok(0)
}
