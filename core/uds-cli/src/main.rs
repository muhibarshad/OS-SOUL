//! UDS CLI - OS Soul Transporter Command Line Interface
//! 
//! This is the main CLI application for UDS, providing a beautiful and intuitive
//! interface for managing Ubuntu system synchronization and restoration.

use clap::{Parser, Subcommand, ValueEnum};
use anyhow::{Result, Context};
use std::path::PathBuf;
use std::collections::HashMap;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use dialoguer::{Confirm, Input, Select};
use comfy_table::{Table, Cell, Color, Attribute};
use tokio;

// Import UDS core functionality
use uds_core::{
    config::UdsConfig,
    storage::Database,
    capture::{PackageCapture, DotfileCapture, DesktopCapture, VaultCapture},
    restore::{RestoreManager, RestoreOptions},
    sync::{SyncManager, SyncOptions},
};

/// ASCII Art Header
const UDS_HEADER: &str = r#"
╔══════════════════════════════════════════════════════════════╗
║                                                              ║
║   ███████╗ █████╗ ██╗   ██╗██████╗ ██╗   ██╗██╗      █████╗  ║
║   ██╔════╝██╔══██╗██║   ██║██╔══██╗██║   ██║██║     ██╔══██╗ ║
║   █████╗  ███████║██║   ██║██████╔╝██║   ██║██║     ███████║ ║
║   ██╔══╝  ██╔══██║██║   ██║██╔══██╗██║   ██║██║     ██╔══██║ ║
║   ██║     ██║  ██║╚██████╔╝██║  ██║╚██████╔╝███████╗██║  ██║ ║
║   ╚═╝     ╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝ ╚═════╝ ╚══════╝╚═╝  ╚═╝ ║
║                                                              ║
║                    OS Soul Transporter                      ║
║               Sync your Ubuntu environment                   ║
╚══════════════════════════════════════════════════════════════╝
"#;

#[derive(Parser)]
#[command(name = "uds")]
#[command(about = "OS Soul Transporter - Sync your Ubuntu environment")]
#[command(long_about = "
UDS (OS Soul Transporter) is a comprehensive system synchronization tool that
captures, syncs, and restores your complete Ubuntu environment including packages,
dotfiles, desktop settings, and encrypted secrets.

Features:
• Complete system state capture and restoration
• Git-based synchronization with conflict resolution
• Encrypted vault for sensitive data
• Beautiful progress tracking and reporting
• Cross-distribution compatibility
")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(author = env!("CARGO_PKG_AUTHORS"))]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose output
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    verbose: u8,
    
    /// Enable dry run mode (don't make actual changes)
    #[arg(long, global = true)]
    dry_run: bool,
    
    /// Configuration file path
    #[arg(short, long, global = true)]
    config: Option<PathBuf>,
    
    /// Data directory path
    #[arg(short, long, global = true)]
    data_dir: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize UDS on this machine
    Init {
        /// Remote repository URL for Git synchronization
        #[arg(long)]
        remote: Option<String>,
        
        /// Skip interactive prompts
        #[arg(long)]
        non_interactive: bool,
    },
    
    /// Capture current system state
    Snap {
        /// Snapshot message/description
        #[arg(short, long)]
        message: Option<String>,
        
        /// Include packages in snapshot
        #[arg(long)]
        packages: bool,
        
        /// Include dotfiles in snapshot
        #[arg(long)]
        dotfiles: bool,
        
        /// Include desktop settings in snapshot
        #[arg(long)]
        desktop: bool,
        
        /// Include encrypted vault in snapshot
        #[arg(long)]
        vault: bool,
        
        /// Custom snapshot name
        #[arg(long)]
        name: Option<String>,
    },
    
    /// Restore from snapshot
    Restore {
        /// Snapshot ID to restore from
        #[arg(long)]
        snapshot_id: Option<String>,
        
        /// Restore from latest snapshot
        #[arg(long)]
        latest: bool,
        
        /// Restore packages
        #[arg(long)]
        packages: bool,
        
        /// Restore dotfiles
        #[arg(long)]
        dotfiles: bool,
        
        /// Restore desktop settings
        #[arg(long)]
        desktop: bool,
        
        /// Restore encrypted vault
        #[arg(long)]
        vault: bool,
        
        /// Overwrite existing files
        #[arg(long)]
        overwrite: bool,
        
        /// Skip confirmation prompts
        #[arg(long, short)]
        yes: bool,
        
        /// Selective restore (specific items only)
        #[arg(long)]
        selective: bool,
    },
    
    /// Sync with remote repository
    Sync {
        /// Pull changes from remote
        #[arg(long)]
        pull: bool,
        
        /// Push changes to remote
        #[arg(long)]
        push: bool,
        
        /// Force sync (skip conflicts)
        #[arg(long)]
        force: bool,
        
        /// Skip package installation during sync
        #[arg(long)]
        skip_packages: bool,
    },
    
    /// List all snapshots
    List {
        /// Show detailed information
        #[arg(long, short)]
        detailed: bool,
        
        /// Filter by date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
        
        /// Limit number of snapshots shown
        #[arg(long)]
        limit: Option<usize>,
    },
    
    /// Show differences between snapshots
    Diff {
        /// First snapshot ID
        snapshot1: String,
        
        /// Second snapshot ID
        snapshot2: String,
        
        /// Show detailed diff
        #[arg(long)]
        detailed: bool,
        
        /// Export diff to file
        #[arg(long)]
        output: Option<PathBuf>,
    },
    
    /// Show current system status
    Status {
        /// Show Git status
        #[arg(long)]
        git: bool,
        
        /// Show package status
        #[arg(long)]
        packages: bool,
        
        /// Show file tracking status
        #[arg(long)]
        files: bool,
    },
    
    /// Manage UDS daemon
    Daemon {
        #[command(subcommand)]
        action: DaemonAction,
    },
    
    /// Open web dashboard
    Ui {
        /// Dashboard port
        #[arg(long, default_value = "8080")]
        port: u16,
        
        /// Open in browser automatically
        #[arg(long)]
        open: bool,
    },
    
    /// Manage secrets vault
    Vault {
        #[command(subcommand)]
        action: VaultAction,
    },
    
    /// Track custom path
    Track {
        /// Path to track
        path: PathBuf,
        
        /// Track recursively
        #[arg(long, short)]
        recursive: bool,
        
        /// Add tag for categorization
        #[arg(long)]
        tag: Option<String>,
    },
    
    /// Run system diagnostics
    Doctor {
        /// Fix issues automatically
        #[arg(long)]
        fix: bool,
        
        /// Check specific component
        #[arg(long)]
        component: Option<String>,
    },
    
    /// Generate shell completions
    Completions {
        #[command(subcommand)]
        shell: Shell,
    },
}

#[derive(Subcommand)]
enum DaemonAction {
    /// Start the daemon
    Start {
        /// Run in background
        #[arg(long)]
        background: bool,
        
        /// Daemon port
        #[arg(long, default_value = "8081")]
        port: u16,
    },
    /// Stop the daemon
    Stop,
    /// Restart the daemon
    Restart,
    /// Show daemon status
    Status,
    /// Show daemon logs
    Logs {
        /// Number of lines to show
        #[arg(long, short)]
        lines: Option<usize>,
        
        /// Follow log output
        #[arg(long, short)]
        follow: bool,
    },
}

#[derive(Subcommand)]
enum VaultAction {
    /// Initialize vault
    Init {
        /// Vault password (will prompt if not provided)
        #[arg(long)]
        password: Option<String>,
    },
    /// Capture secrets to vault
    Capture {
        /// Include SSH keys
        #[arg(long)]
        ssh: bool,
        
        /// Include GPG keys
        #[arg(long)]
        gpg: bool,
        
        /// Include AWS credentials
        #[arg(long)]
        aws: bool,
        
        /// Include Docker config
        #[arg(long)]
        docker: bool,
    },
    /// Restore secrets from vault
    Restore {
        /// Vault password (will prompt if not provided)
        #[arg(long)]
        password: Option<String>,
        
        /// Restore to specific location
        #[arg(long)]
        to: Option<PathBuf>,
    },
    /// Show vault status
    Status,
    /// Change vault password
    ChangePassword,
}

#[derive(ValueEnum, Clone)]
enum Shell {
    Bash,
    Zsh,
    Fish,
    PowerShell,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize logging based on verbosity
    init_logging(cli.verbose);
    
    // Print header
    print_header();
    
    // Load configuration
    let config = load_config(&cli).await?;
    
    // Initialize database
    let database = Database::new(&config.data_directory.join("uds.db")).await?;
    
    // Execute command
    match cli.command {
        Commands::Init { remote, non_interactive } => {
            handle_init(config, database, remote, non_interactive).await
        }
        Commands::Snap { message, packages, dotfiles, desktop, vault, name } => {
            handle_snap(config, database, message, packages, dotfiles, desktop, vault, name).await
        }
        Commands::Restore { snapshot_id, latest, packages, dotfiles, desktop, vault, overwrite, yes, selective } => {
            handle_restore(config, database, snapshot_id, latest, packages, dotfiles, desktop, vault, overwrite, yes, selective).await
        }
        Commands::Sync { pull, push, force, skip_packages } => {
            handle_sync(config, database, pull, push, force, skip_packages).await
        }
        Commands::List { detailed, date, limit } => {
            handle_list(config, database, detailed, date, limit).await
        }
        Commands::Diff { snapshot1, snapshot2, detailed, output } => {
            handle_diff(config, database, snapshot1, snapshot2, detailed, output).await
        }
        Commands::Status { git, packages, files } => {
            handle_status(config, database, git, packages, files).await
        }
        Commands::Daemon { action } => {
            handle_daemon(action).await
        }
        Commands::Ui { port, open } => {
            handle_ui(config, port, open).await
        }
        Commands::Vault { action } => {
            handle_vault(config, database, action).await
        }
        Commands::Track { path, recursive, tag } => {
            handle_track(config, database, path, recursive, tag).await
        }
        Commands::Doctor { fix, component } => {
            handle_doctor(config, database, fix, component).await
        }
        Commands::Completions { shell } => {
            handle_completions(shell)
        }
    }
}

/// Initialize logging based on verbosity level
fn init_logging(verbosity: u8) {
    use tracing_subscriber::{fmt, EnvFilter};
    
    let filter = match verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    
    fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(filter.parse().unwrap()))
        .init();
}

/// Print beautiful ASCII art header
fn print_header() {
    println!("{}", UDS_HEADER.bright_cyan());
    println!();
}

/// Load configuration from file or create default
async fn load_config(cli: &Cli) -> Result<UdsConfig> {
    let mut config = if let Some(config_path) = &cli.config {
        // Load from specified config file
        let config_content = tokio::fs::read_to_string(config_path)
            .await
            .context("Failed to read config file")?;
        
        toml::from_str(&config_content)
            .context("Failed to parse config file")?
    } else {
        // Use default config
        UdsConfig::default()
    };
    
    // Override with CLI arguments
    if let Some(data_dir) = &cli.data_dir {
        config.data_directory = data_dir.clone();
    }
    
    // Apply dry run flag
    if cli.dry_run {
        config.dry_run = true;
    }
    
    Ok(config)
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
