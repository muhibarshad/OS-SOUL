use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use std::io::Write;
use uds::config::Paths;
use uds::engine::Engine;

#[derive(Parser)]
#[command(
    name = "uds",
    version,
    about = "OS Soul Transporter: capture, sync and restore your Linux dev environment"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the background daemon (API, live dashboard events, file watcher)
    Daemon {
        /// Address to listen on (default 127.0.0.1:8888, or $UDS_ADDR)
        #[arg(long)]
        addr: Option<String>,
        /// Do not watch files or packages
        #[arg(long)]
        no_watch: bool,
    },
    /// Show what this machine has captured and synced
    Status,
    /// Capture packages, dotfiles and desktop settings now
    Snapshot {
        #[arg(short, long)]
        message: Option<String>,
        #[arg(short, long)]
        tag: Vec<String>,
    },
    /// List snapshots (this machine by default)
    List {
        /// List every machine's snapshots
        #[arg(long)]
        all: bool,
    },
    /// Show one snapshot
    Show { id: String },
    /// Compare two snapshots
    Diff { a: String, b: String },
    /// Restore a snapshot onto this machine
    Restore {
        id: String,
        /// Only show what would change
        #[arg(long)]
        dry_run: bool,
        /// Also run the package install script (uses sudo for system packages)
        #[arg(long)]
        install: bool,
        /// Restore dotfiles only
        #[arg(long)]
        files_only: bool,
        /// Do not keep backups of files that get overwritten
        #[arg(long)]
        no_backup: bool,
    },
    /// Commit snapshots and sync with the git remote
    Sync,
    /// Set the git remote used for sync
    Remote { url: String },
    /// List machines known through sync
    Machines,
    /// Print the dashboard API token
    Token {
        #[arg(long)]
        rotate: bool,
    },
    /// Print a link that opens the dashboard already connected to this daemon
    Connect {
        #[arg(long)]
        dashboard: Option<String>,
    },
    /// Start tracking a file or directory (e.g. ~/.config/kitty)
    Track { path: String },
    /// Stop tracking a file or directory
    Untrack { path: String },
}

fn human(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    format!("{v:.1} {}", units[i])
}

fn print_snapshot_line(s: &uds::model::Snapshot) {
    println!(
        "{}  {}  {:<14} {:>4} files {:>5} pkgs  [{}]  {}",
        s.id,
        s.timestamp.format("%Y-%m-%d %H:%M"),
        s.machine_name,
        s.file_count,
        s.package_count,
        s.sync_status,
        s.message.clone().unwrap_or_default()
    );
}

fn to_display(paths: &Paths, p: &str) -> Result<String> {
    if p.starts_with("~/") {
        return Ok(p.to_string());
    }
    let abs = std::fs::canonicalize(p).unwrap_or_else(|_| std::path::PathBuf::from(p));
    paths
        .to_display(&abs)
        .context("only paths inside your home directory can be tracked")
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("UDS_LOG")
                .unwrap_or_else(|_| "uds=info".into()),
        )
        .with_writer(std::io::stderr)
        .init();
    let cli = Cli::parse();
    let paths = Paths::from_env()?;
    paths.ensure()?;

    match cli.cmd {
        Cmd::Daemon { addr, no_watch } => {
            let engine = Engine::open(paths.clone())?;
            let token = uds::load_or_create_token(&paths, false)?;
            let addr = addr.unwrap_or_else(uds::daemon_addr);
            let listener = tokio::net::TcpListener::bind(&addr)
                .await
                .with_context(|| format!("cannot listen on {addr}"))?;
            if !no_watch {
                uds::watcher::spawn(engine.clone());
            }
            eprintln!(
                "uds daemon {} listening on http://{addr}",
                uds::engine::VERSION
            );
            eprintln!(
                "machine: {} ({})",
                engine.machine_name(),
                engine.machine_id()
            );
            eprintln!("open the dashboard with: uds connect");
            let app = uds::api::router(engine, token);
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await?;
        }
        Cmd::Status => {
            let e = Engine::open(paths.clone())?;
            let s = e.status();
            let sync = e.sync_status();
            let m = e.metrics();
            println!("machine      {} ({})", s.hostname, s.machine_id);
            println!(
                "snapshots    {} (today {})",
                s.total_snapshots, m.snapshots_today
            );
            println!(
                "tracked      {} files, {} packages in the latest snapshot",
                m.total_files, m.total_packages
            );
            println!("storage      {}", human(m.storage_used));
            println!(
                "sync         {} | last {}",
                if sync.configured {
                    sync.remote_url.as_str()
                } else {
                    "no remote set (uds remote <url>)"
                },
                sync.last_sync
                    .map(|t| t.format("%Y-%m-%d %H:%M UTC").to_string())
                    .unwrap_or_else(|| "never".into())
            );
            println!("data dir     {}", paths.data.display());
        }
        Cmd::Snapshot { message, tag } => {
            let e = Engine::open(paths)?;
            let s = e.create_snapshot(message, tag).await?;
            println!("Created snapshot {}", s.id);
            println!(
                "  {} files ({}), {} packages",
                s.file_count,
                human(s.size),
                s.package_count
            );
            for (m, n) in &s.packages_by_manager {
                println!("    {m}: {n}");
            }
            if let Some(d) = &s.diff_summary {
                println!(
                    "  since the last snapshot: +{} / -{} packages, {} file changes",
                    d.added_packages, d.removed_packages, d.modified_files
                );
            }
        }
        Cmd::List { all } => {
            let e = Engine::open(paths)?;
            let list = if all {
                e.snapshots(None)
            } else {
                e.snapshots(Some(e.machine_id()))
            };
            if list.is_empty() {
                println!("No snapshots yet. Run: uds snapshot -m \"first\"");
            }
            for s in &list {
                print_snapshot_line(s);
            }
        }
        Cmd::Show { id } => {
            let e = Engine::open(paths)?;
            let m = e.store.manifest(&id)?;
            print_snapshot_line(&e.snapshot(&id)?);
            println!(
                "os: {} {} ({})",
                m.os.os,
                m.os.os_version.clone().unwrap_or_default(),
                m.os.arch
            );
            println!("\nfiles:");
            for f in &m.files {
                println!("  {:>9}  {}", human(f.size), f.path);
            }
            println!("\npackages:");
            for p in &m.packages {
                println!("  {:<8} {} {}", p.manager, p.name, p.version);
            }
            for w in &m.warnings {
                println!("warning: {w}");
            }
        }
        Cmd::Diff { a, b } => {
            let e = Engine::open(paths)?;
            let d = e.diff(&a, &b)?;
            for p in &d.added_packages {
                println!("+ pkg  {}:{} {}", p.manager, p.name, p.version);
            }
            for p in &d.removed_packages {
                println!("- pkg  {}:{} {}", p.manager, p.name, p.version);
            }
            for p in &d.modified_packages {
                println!(
                    "~ pkg  {}:{} {} -> {}",
                    p.manager, p.name, p.old_version, p.new_version
                );
            }
            for f in &d.added_files {
                println!("+ file {}", f.path);
            }
            for f in &d.removed_files {
                println!("- file {}", f.path);
            }
            for f in &d.modified_files {
                println!("~ file {}", f.path);
            }
        }
        Cmd::Restore {
            id,
            dry_run,
            install,
            files_only,
            no_backup,
        } => {
            let e = Engine::open(paths.clone())?;
            let plan = e
                .restore(&id, true, !files_only, dry_run, !no_backup)
                .await?;
            let changed: Vec<_> = plan
                .files
                .iter()
                .filter(|f| f.action != "unchanged")
                .collect();
            println!(
                "{} {} file(s), {} unchanged; {} package(s) missing on this machine",
                if dry_run { "Would restore" } else { "Restored" },
                changed.len(),
                plan.files.len() - changed.len(),
                plan.packages.len()
            );
            for f in &changed {
                println!("  {:<6} {}", f.action, f.path);
            }
            for s in &plan.skipped {
                println!("  skipped {s}");
            }
            if let Some(b) = &plan.backup_dir {
                println!("Backups of overwritten files: {b}");
            }
            if let Some(err) = &plan.error_message {
                println!("Errors: {err}");
            }
            if !files_only && !dry_run {
                let script = paths.data.join("restores").join(format!("{}.sh", plan.id));
                std::fs::write(&script, &plan.script)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700))?;
                }
                if install {
                    println!("Running {} ...", script.display());
                    let st = std::process::Command::new("bash").arg(&script).status()?;
                    if !st.success() {
                        bail!("the install script reported failures");
                    }
                } else if !plan.packages.is_empty() {
                    println!(
                        "Install the missing packages with:\n  bash {}\n(or re-run with --install)",
                        script.display()
                    );
                }
            }
        }
        Cmd::Sync => {
            let e = Engine::open(paths)?;
            let r = e.sync().await?;
            println!("{}", r.message);
            if let Some(c) = r.commit {
                println!("commit {}", &c[..c.len().min(12)]);
            }
        }
        Cmd::Remote { url } => {
            let e = Engine::open(paths)?;
            e.update_settings(&serde_json::json!({ "sync": { "git_remote_url": url } }))?;
            println!("Sync remote set. Run: uds sync");
        }
        Cmd::Machines => {
            let e = Engine::open(paths)?;
            for m in e.machines() {
                println!(
                    "{} {:<16} {:<14} {} snapshots, {} packages, last seen {}",
                    if m.is_current { "*" } else { " " },
                    m.id,
                    m.hostname,
                    m.snapshot_count,
                    m.package_count.unwrap_or(0),
                    m.last_seen.format("%Y-%m-%d %H:%M")
                );
            }
        }
        Cmd::Token { rotate } => {
            let t = uds::load_or_create_token(&paths, rotate)?;
            println!("{t}");
            if rotate {
                eprintln!("Token rotated. Restart the daemon and reconnect the dashboard.");
            }
        }
        Cmd::Connect { dashboard } => {
            let token = uds::load_or_create_token(&paths, false)?;
            let dash = dashboard
                .or_else(|| std::env::var("UDS_DASHBOARD_URL").ok())
                .unwrap_or_else(|| uds::DEFAULT_DASHBOARD.to_string());
            let daemon = format!("http://{}", uds::daemon_addr());
            println!("Open this link to connect the dashboard to this machine:\n");
            println!("{}", uds::connect_link(&dash, &daemon, &token));
            println!("\n(The token stays in the link fragment, which is never sent to the dashboard's server.)");
        }
        Cmd::Track { path } => {
            let e = Engine::open(paths.clone())?;
            let d = to_display(&paths, &path)?;
            let mut list = e.settings().tracking.tracked_directories;
            if !list.contains(&d) {
                list.push(d.clone());
            }
            e.update_settings(&serde_json::json!({ "tracking": { "tracked_directories": list } }))?;
            println!("Tracking {d}");
        }
        Cmd::Untrack { path } => {
            let e = Engine::open(paths.clone())?;
            let d = to_display(&paths, &path)?;
            let list: Vec<String> = e
                .settings()
                .tracking
                .tracked_directories
                .into_iter()
                .filter(|x| x != &d)
                .collect();
            e.update_settings(&serde_json::json!({ "tracking": { "tracked_directories": list } }))?;
            println!("No longer tracking {d}");
        }
    }
    let _ = std::io::stdout().flush();
    Ok(())
}
