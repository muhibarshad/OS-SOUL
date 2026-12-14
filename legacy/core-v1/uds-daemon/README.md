# UDS Daemon - Background Synchronization Service

High-performance background daemon for UDS with auto-sync, file watching, REST API, and WebSocket support.

## Features
- Auto-sync every 30 minutes (configurable)
- Real-time file change detection
- REST API on localhost:8888
- WebSocket real-time updates
- Full systemd integration
- Graceful shutdown handling
- Dual logging (journald + file)

## Installation
```bash
cargo build --release
sudo cp target/release/uds-daemon /usr/bin/
systemctl --user enable uds-daemon
systemctl --user start uds-daemon
```

## API Endpoints
- `GET /health` - Health check
- `GET /status` - Daemon status
- `POST /sync` - Manual sync
- `GET /snapshots` - List snapshots
- `GET /logs` - Real-time logs (SSE)
- `GET /ws` - WebSocket connection

## Configuration
Location: `~/.config/uds/daemon.toml`
```toml
[general]
bind_address = "127.0.0.1"
port = 8888
sync_interval_minutes = 30
enable_file_watching = true
log_level = "info"
```

## Systemd Integration
```bash
# Enable service
systemctl --user enable uds-daemon

# Start service
systemctl --user start uds-daemon

# View logs
journalctl --user -u uds-daemon -f

# Stop service
systemctl --user stop uds-daemon
```

## WebSocket Events
- `sync_started`
- `sync_progress { stage, percent }`
- `sync_completed { snapshot_id }`
- `file_changed { path, kind }`
- `error { message }`

## Troubleshooting
```bash
# Check status
systemctl --user status uds-daemon

# View logs
journalctl --user -u uds-daemon -n 50

# Test API
curl http://localhost:8888/health

# Debug mode
RUST_LOG=debug uds-daemon
```

## Security
- Binds to localhost by default
- Runs as non-root user
- Configurable file permissions
- CORS support for web UI
