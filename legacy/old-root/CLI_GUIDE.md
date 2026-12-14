# UDS Command Line Guide

## Current Status
✅ **Backend API**: Running on http://localhost:8888  
✅ **Frontend**: Available at http://localhost:3000  
✅ **API Endpoints**: All working via curl/HTTP requests

## Using UDS via API (Current Method)

### 1. Check System Status
```bash
curl http://localhost:8888/api/v1/status
```

### 2. List Snapshots
```bash
curl http://localhost:8888/api/v1/snapshots
```

### 3. Create Snapshot
```bash
curl -X POST http://localhost:8888/api/v1/snapshots \
  -H "Content-Type: application/json" \
  -d '{
    "description": "My snapshot",
    "capture_packages": true,
    "capture_dotfiles": true,
    "tags": ["backup"]
  }'
```

### 4. Trigger Sync
```bash
curl -X POST http://localhost:8888/api/v1/sync/trigger \
  -H "Content-Type: application/json" \
  -d '{}'
```

### 5. Get Snapshot Details
```bash
curl http://localhost:8888/api/v1/snapshots/snap_abc123def456
```

### 6. Trigger Restore
```bash
curl -X POST http://localhost:8888/api/v1/restore \
  -H "Content-Type: application/json" \
  -d '{"snapshot_id": "snap_abc123def456"}'
```

## Web Dashboard
Visit http://localhost:3000 for the full web interface with:
- Dashboard with real-time status
- Snapshot management
- File browser
- Package explorer
- Settings

## WebSocket Events
Connect to ws://localhost:8888/ws for real-time updates:
- Snapshot creation progress
- Sync status updates
- Error notifications
