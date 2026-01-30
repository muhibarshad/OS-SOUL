//! UDS Background Daemon - System synchronization service
//! 
//! This daemon runs in the background to provide automatic synchronization,
//! file watching, REST API, and WebSocket real-time updates for UDS.

use anyhow::{Result, Context};
use axum::{
    extract::{ws::WebSocketUpgrade, Path, Query, State},
    http::StatusCode,
    response::{sse::Event, Html, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use futures::{stream::Stream, StreamExt};
use notify::{Config, Event as NotifyEvent, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    signal,
    sync::{broadcast, RwLock},
    task::JoinHandle,
    time::interval,
};
use tower_http::{
    cors::CorsLayer,
    services::ServeDir,
    trace::TraceLayer,
};
use tracing::{error, info, warn, Level};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

// Import UDS core functionality
use uds_core::{
    config::UdsConfig,
    storage::Database,
    sync::{SyncManager, SyncOptions},
    capture::{PackageCapture, DotfileCapture, DesktopCapture, VaultCapture},
};

/// Daemon configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DaemonConfig {
    /// Bind address for HTTP server
    bind_address: String,
    /// Port for HTTP server
    port: u16,
    /// Auto-sync interval in minutes
    sync_interval_minutes: u64,
    /// Enable file watching
    enable_file_watching: bool,
    /// Directories to watch for changes
    watch_directories: Vec<PathBuf>,
    /// Log level
    log_level: String,
    /// Enable systemd integration
    enable_systemd: bool,
    /// Maximum log file size in MB
    max_log_size_mb: u64,
    /// Number of log files to keep
    log_files_to_keep: usize,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            bind_address: "127.0.0.1".to_string(),
            port: 8888,
            sync_interval_minutes: 30,
            enable_file_watching: true,
            watch_directories: vec![
                PathBuf::from("/home"),
                PathBuf::from("/etc"),
                PathBuf::from("/usr/local/bin"),
            ],
            log_level: "info".to_string(),
            enable_systemd: true,
            max_log_size_mb: 100,
            log_files_to_keep: 5,
        }
    }
}

/// Daemon state shared across handlers
#[derive(Clone)]
struct DaemonState {
    config: Arc<RwLock<DaemonConfig>>,
    uds_config: Arc<UdsConfig>,
    database: Arc<Database>,
    sync_manager: Arc<SyncManager>,
    event_sender: broadcast::Sender<DaemonEvent>,
    last_sync: Arc<RwLock<Option<Instant>>>,
    sync_in_progress: Arc<RwLock<bool>>,
    file_changes: Arc<RwLock<Vec<FileChange>>>,
}

/// Daemon events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
enum DaemonEvent {
    SyncStarted,
    SyncProgress { stage: String, percent: u8 },
    SyncCompleted { snapshot_id: String },
    SyncFailed { error: String },
    FileChanged { path: String, kind: String },
    Error { message: String },
    StatusUpdate { status: DaemonStatus },
}

/// File change information
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FileChange {
    path: PathBuf,
    kind: String,
    timestamp: chrono::DateTime<chrono::Utc>,
}

/// Daemon status
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DaemonStatus {
    uptime_seconds: u64,
    last_sync: Option<chrono::DateTime<chrono::Utc>>,
    sync_in_progress: bool,
    auto_sync_enabled: bool,
    file_watching_enabled: bool,
    watched_directories: Vec<PathBuf>,
    recent_file_changes: Vec<FileChange>,
    total_syncs: u64,
    successful_syncs: u64,
    failed_syncs: u64,
}

/// API response wrapper
#[derive(Debug, Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
    timestamp: chrono::DateTime<chrono::Utc>,
}

impl<T> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            timestamp: chrono::Utc::now(),
        }
    }

    fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
            timestamp: chrono::Utc::now(),
        }
    }
}

/// Query parameters for API endpoints
#[derive(Debug, Deserialize)]
struct StatusQuery {
    detailed: Option<bool>,
}

/// Sync request payload
#[derive(Debug, Deserialize)]
struct SyncRequest {
    force: Option<bool>,
    components: Option<Vec<String>>,
}

/// Snapshot query parameters
#[derive(Debug, Deserialize)]
struct SnapshotQuery {
    limit: Option<usize>,
    detailed: Option<bool>,
    since: Option<String>,
}

/// Main daemon service
struct DaemonService {
    config: DaemonConfig,
    state: DaemonState,
    file_watcher: Option<RecommendedWatcher>,
    sync_task: Option<JoinHandle<()>>,
    start_time: Instant,
    stats: Arc<RwLock<DaemonStats>>,
}

/// Daemon statistics
#[derive(Debug, Default)]
struct DaemonStats {
    total_syncs: u64,
    successful_syncs: u64,
    failed_syncs: u64,
    file_changes_detected: u64,
    uptime_start: Instant,
}

impl DaemonService {
    /// Create new daemon service
    async fn new(uds_config: UdsConfig, database: Database) -> Result<Self> {
        // Load daemon config
        let daemon_config = Self::load_daemon_config(&uds_config).await?;
        
        // Initialize UDS components
        let sync_manager = Arc::new(SyncManager::new(uds_config.clone(), database.clone())?);
        
        // Create event channel
        let (event_sender, _) = broadcast::channel(1000);
        
        // Create shared state
        let state = DaemonState {
            config: Arc::new(RwLock::new(daemon_config.clone())),
            uds_config: Arc::new(uds_config),
            database: Arc::new(database),
            sync_manager,
            event_sender,
            last_sync: Arc::new(RwLock::new(None)),
            sync_in_progress: Arc::new(RwLock::new(false)),
            file_changes: Arc::new(RwLock::new(Vec::new())),
        };
        
        let service = Self {
            config: daemon_config,
            state,
            file_watcher: None,
            sync_task: None,
            start_time: Instant::now(),
            stats: Arc::new(RwLock::new(DaemonStats::default())),
        };
        
        Ok(service)
    }

    /// Load daemon configuration
    async fn load_daemon_config(uds_config: &UdsConfig) -> Result<DaemonConfig> {
        let config_path = uds_config.data_directory.join("daemon.toml");
        
        if config_path.exists() {
            let config_content = tokio::fs::read_to_string(&config_path).await
                .context("Failed to read daemon config")?;
            
            toml::from_str(&config_content)
                .context("Failed to parse daemon config")
        } else {
            // Create default config
            let default_config = DaemonConfig::default();
            let config_content = toml::to_string_pretty(&default_config)
                .context("Failed to serialize default daemon config")?;
            
            tokio::fs::write(&config_path, config_content).await
                .context("Failed to write default daemon config")?;
            
            Ok(default_config)
        }
    }

    /// Start the daemon service
    async fn start(&mut self) -> Result<()> {
        info!("Starting UDS Daemon v{}", env!("CARGO_PKG_VERSION"));
        
        // Initialize logging
        self.setup_logging().await?;
        
        // Start file watcher if enabled
        if self.config.enable_file_watching {
            self.start_file_watcher().await?;
        }
        
        // Start auto-sync task
        self.start_auto_sync().await?;
        
        // Start HTTP server
        self.start_http_server().await?;
        
        info!("UDS Daemon started successfully on {}:{}", 
              self.config.bind_address, self.config.port);
        
        Ok(())
    }

    /// Setup logging to both journald and file
    async fn setup_logging(&self) -> Result<()> {
        let log_dir = self.state.uds_config.data_directory.join("logs");
        tokio::fs::create_dir_all(&log_dir).await?;
        
        let file_appender = tracing_appender::rolling::daily(&log_dir, "daemon.log");
        let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
        
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(std::io::stdout)
                    .with_ansi(true)
                    .with_target(false)
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(non_blocking)
                    .with_ansi(false)
                    .json()
            )
            .with(EnvFilter::from_default_env().add_directive(
                self.config.log_level.parse().unwrap_or(Level::INFO)
            ))
            .init();
        
        Ok(())
    }

    /// Start file watcher
    async fn start_file_watcher(&mut self) -> Result<()> {
        use notify::EventKind;
        
        let (tx, rx) = std::sync::mpsc::channel();
        let mut watcher = RecommendedWatcher::new(
            move |res: Result<NotifyEvent, notify::Error>| {
                if let Ok(event) = res {
                    let _ = tx.send(event);
                }
            },
            Config::default(),
        )?;
        
        // Watch directories
        for dir in &self.config.watch_directories {
            if dir.exists() {
                watcher.watch(dir, RecursiveMode::Recursive)?;
                info!("Watching directory: {}", dir.display());
            } else {
                warn!("Directory does not exist: {}", dir.display());
            }
        }
        
        self.file_watcher = Some(watcher);
        
        // Spawn file change handler
        let event_sender = self.state.event_sender.clone();
        let file_changes = self.state.file_changes.clone();
        
        tokio::spawn(async move {
            while let Ok(event) = rx.recv() {
                if event.kind.is_modify() || event.kind.is_create() || event.kind.is_remove() {
                    for path in event.paths {
                        let change = FileChange {
                            path: path.clone(),
                            kind: format!("{:?}", event.kind),
                            timestamp: chrono::Utc::now(),
                        };
                        
                        // Store change
                        {
                            let mut changes = file_changes.write().await;
                            changes.push(change.clone());
                            
                            // Keep only last 100 changes
                            if changes.len() > 100 {
                                changes.remove(0);
                            }
                        }
                        
                        // Send event
                        let event = DaemonEvent::FileChanged {
                            path: path.to_string_lossy().to_string(),
                            kind: format!("{:?}", event.kind),
                        };
                        
                        let _ = event_sender.send(event);
                    }
                }
            }
        });
        
        info!("File watcher started");
        Ok(())
    }

    /// Start auto-sync task
    async fn start_auto_sync(&mut self) -> Result<()> {
        let sync_interval = Duration::from_secs(self.config.sync_interval_minutes * 60);
        let sync_manager = self.state.sync_manager.clone();
        let event_sender = self.state.event_sender.clone();
        let last_sync = self.state.last_sync.clone();
        let sync_in_progress = self.state.sync_in_progress.clone();
        let stats = self.stats.clone();
        
        let sync_task = tokio::spawn(async move {
            let mut interval = interval(sync_interval);
            interval.tick().await; // Skip first tick
            
            loop {
                interval.tick().await;
                
                // Check if sync is already in progress
                {
                    let in_progress = *sync_in_progress.read().await;
                    if in_progress {
                        info!("Sync already in progress, skipping auto-sync");
                        continue;
                    }
                }
                
                info!("Starting auto-sync");
                
                // Send sync started event
                let _ = event_sender.send(DaemonEvent::SyncStarted);
                
                // Mark sync as in progress
                *sync_in_progress.write().await = true;
                
                // Perform sync
                let sync_options = SyncOptions {
                    auto_pull: true,
                    auto_push: true,
                    force_sync: false,
                    dry_run: false,
                    ..Default::default()
                };
                
                match sync_manager.sync_all(sync_options).await {
                    Ok(result) => {
                        info!("Auto-sync completed successfully");
                        
                        // Update stats
                        {
                            let mut stats_guard = stats.write().await;
                            stats_guard.total_syncs += 1;
                            stats_guard.successful_syncs += 1;
                        }
                        
                        // Update last sync time
                        *last_sync.write().await = Some(Instant::now());
                        
                        // Send completion event
                        let _ = event_sender.send(DaemonEvent::SyncCompleted {
                            snapshot_id: uuid::Uuid::new_v4().to_string(),
                        });
                    }
                    Err(e) => {
                        error!("Auto-sync failed: {}", e);
                        
                        // Update stats
                        {
                            let mut stats_guard = stats.write().await;
                            stats_guard.total_syncs += 1;
                            stats_guard.failed_syncs += 1;
                        }
                        
                        // Send error event
                        let _ = event_sender.send(DaemonEvent::SyncFailed {
                            error: e.to_string(),
                        });
                    }
                }
                
                // Mark sync as completed
                *sync_in_progress.write().await = false;
            }
        });
        
        self.sync_task = Some(sync_task);
        info!("Auto-sync task started (interval: {} minutes)", self.config.sync_interval_minutes);
        
        Ok(())
    }

    /// Start HTTP server
    async fn start_http_server(&self) -> Result<()> {
        let app = self.create_router().await;
        
        let bind_addr: SocketAddr = format!("{}:{}", self.config.bind_address, self.config.port)
            .parse()
            .context("Invalid bind address")?;
        
        info!("Starting HTTP server on {}", bind_addr);
        
        axum::Server::bind(&bind_addr)
            .serve(app.into_make_service())
            .with_graceful_shutdown(self.shutdown_signal())
            .await?;
        
        Ok(())
    }

    /// Create Axum router
    async fn create_router(&self) -> Router {
        let state = self.state.clone();
        
        Router::new()
            // API routes
            .route("/status", get(status_handler))
            .route("/sync", post(sync_handler))
            .route("/snapshots", get(list_snapshots_handler))
            .route("/snapshots/:id", get(get_snapshot_handler))
            .route("/logs", get(logs_handler))
            .route("/ws", get(websocket_handler))
            .route("/health", get(health_handler))
            
            // Static files
            .nest_service("/static", ServeDir::new("static"))
            
            // CORS
            .layer(CorsLayer::permissive())
            
            // Tracing
            .layer(TraceLayer::new_for_http())
            
            // State
            .with_state(state)
    }

    /// Handle graceful shutdown
    async fn shutdown_signal(&self) {
        let ctrl_c = async {
            signal::ctrl_c()
                .await
                .expect("failed to install Ctrl+C handler");
        };

        #[cfg(unix)]
        let terminate = async {
            signal::unix::signal(signal::unix::SignalKind::terminate())
                .expect("failed to install signal handler")
                .recv()
                .await;
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => {
                info!("Received Ctrl+C, shutting down gracefully");
            },
            _ = terminate => {
                info!("Received SIGTERM, shutting down gracefully");
            },
        }
        
        info!("UDS Daemon shutting down");
    }
}

/// API Handlers

/// Health check endpoint
async fn health_handler() -> impl IntoResponse {
    Json(ApiResponse::success(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now(),
        "version": env!("CARGO_PKG_VERSION")
    })))
}

/// Status endpoint
async fn status_handler(
    State(state): State<DaemonState>,
    Query(query): Query<StatusQuery>,
) -> impl IntoResponse {
    let config = state.config.read().await;
    let last_sync = state.last_sync.read().await;
    let sync_in_progress = *state.sync_in_progress.read().await;
    let file_changes = state.file_changes.read().await;
    
    let status = DaemonStatus {
        uptime_seconds: 0, // TODO: calculate from start time
        last_sync: None, // TODO: convert from Instant
        sync_in_progress,
        auto_sync_enabled: true,
        file_watching_enabled: config.enable_file_watching,
        watched_directories: config.watch_directories.clone(),
        recent_file_changes: file_changes.clone(),
        total_syncs: 0, // TODO: get from stats
        successful_syncs: 0,
        failed_syncs: 0,
    };
    
    Json(ApiResponse::success(status))
}

/// Manual sync endpoint
async fn sync_handler(
    State(state): State<DaemonState>,
    Json(payload): Json<SyncRequest>,
) -> impl IntoResponse {
    // Check if sync is already in progress
    {
        let sync_in_progress = *state.sync_in_progress.read().await;
        if sync_in_progress && !payload.force.unwrap_or(false) {
            return Json(ApiResponse::error("Sync already in progress".to_string()));
        }
    }
    
    // Send sync started event
    let _ = state.event_sender.send(DaemonEvent::SyncStarted);
    
    // Mark sync as in progress
    *state.sync_in_progress.write().await = true;
    
    // Perform sync
    let sync_manager = state.sync_manager.clone();
    let event_sender = state.event_sender.clone();
    let sync_in_progress = state.sync_in_progress.clone();
    
    tokio::spawn(async move {
        let sync_options = SyncOptions {
            force_sync: payload.force.unwrap_or(false),
            dry_run: false,
            ..Default::default()
        };
        
        match sync_manager.sync_all(sync_options).await {
            Ok(result) => {
                let _ = event_sender.send(DaemonEvent::SyncCompleted {
                    snapshot_id: uuid::Uuid::new_v4().to_string(),
                });
            }
            Err(e) => {
                let _ = event_sender.send(DaemonEvent::SyncFailed {
                    error: e.to_string(),
                });
            }
        }
        
        *sync_in_progress.write().await = false;
    });
    
    Json(ApiResponse::success(serde_json::json!({
        "message": "Sync started"
    })))
}

/// List snapshots endpoint
async fn list_snapshots_handler(
    State(state): State<DaemonState>,
    Query(query): Query<SnapshotQuery>,
) -> impl IntoResponse {
    // TODO: Implement snapshot listing
    Json(ApiResponse::success(serde_json::json!({
        "snapshots": [],
        "total": 0
    })))
}

/// Get snapshot details endpoint
async fn get_snapshot_handler(
    State(state): State<DaemonState>,
    Path(snapshot_id): Path<String>,
) -> impl IntoResponse {
    // TODO: Implement snapshot details
    Json(ApiResponse::success(serde_json::json!({
        "id": snapshot_id,
        "details": null
    })))
}

/// Logs streaming endpoint (SSE)
async fn logs_handler(
    State(state): State<DaemonState>,
) -> impl IntoResponse {
    let mut event_stream = state.event_sender.subscribe();
    
    let stream = Stream::poll_fn(move |cx| {
        match event_stream.poll_recv(cx) {
            std::task::Poll::Ready(Some(event)) => {
                let json = serde_json::to_string(&event).unwrap_or_default();
                std::task::Poll::Ready(Some(Ok(Event::default().data(json))))
            }
            std::task::Poll::Ready(None) => std::task::Poll::Ready(None),
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    });
    
    Sse::new(stream).into_response()
}

/// WebSocket handler for real-time updates
async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<DaemonState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_websocket(socket, state))
}

/// Handle WebSocket connection
async fn handle_websocket(
    mut socket: axum::extract::ws::WebSocket,
    state: DaemonState,
) {
    let mut event_stream = state.event_sender.subscribe();
    
    loop {
        tokio::select! {
            // Handle incoming WebSocket messages
            msg = socket.recv() => {
                match msg {
                    Some(Ok(axum::extract::ws::Message::Text(text))) => {
                        // Handle client messages
                        if let Ok(event) = serde_json::from_str::<DaemonEvent>(&text) {
                            // Process client event
                            tracing::debug!("Received WebSocket event: {:?}", event);
                        }
                    }
                    Some(Ok(_)) => {
                        // Handle other message types
                    }
                    Some(Err(e)) => {
                        error!("WebSocket error: {}", e);
                        break;
                    }
                    None => {
                        // Connection closed
                        break;
                    }
                }
            }
            
            // Send daemon events to client
            event = event_stream.recv() => {
                match event {
                    Ok(event) => {
                        if let Ok(json) = serde_json::to_string(&event) {
                            if socket.send(axum::extract::ws::Message::Text(json)).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    }
}

/// Generate systemd service file content
fn generate_systemd_service() -> &'static str {
    r#"[Unit]
Description=UDS Background Sync Daemon
After=network.target

[Service]
Type=simple
User=%u
ExecStart=/usr/bin/uds-daemon
Restart=on-failure
RestartSec=10
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=default.target
"#
}

/// Install systemd service
async fn install_systemd_service() -> Result<()> {
    let service_content = generate_systemd_service();
    let service_path = "/etc/systemd/user/uds-daemon.service";
    
    // TODO: Implement service installation
    info!("Systemd service installation not yet implemented");
    
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize basic logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    
    info!("UDS Daemon v{} starting...", env!("CARGO_PKG_VERSION"));
    
    // Load UDS configuration
    let uds_config = UdsConfig::default();
    
    // Initialize database
    let database = Database::new(&uds_config.data_directory.join("uds.db")).await?;
    
    // Create and start daemon service
    let mut daemon_service = DaemonService::new(uds_config, database).await?;
    
    // Handle command line arguments
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "install-systemd" => {
                install_systemd_service().await?;
                return Ok(());
            }
            "generate-systemd" => {
                println!("{}", generate_systemd_service());
                return Ok(());
            }
            _ => {
                eprintln!("Unknown argument: {}", args[1]);
                eprintln!("Usage: uds-daemon [install-systemd|generate-systemd]");
                std::process::exit(1);
            }
        }
    }
    
    // Start the daemon
    daemon_service.start().await?;
    
    Ok(())
}
