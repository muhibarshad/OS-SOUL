# UDS API - REST API Server

Comprehensive REST API for UDS with WebSocket support, OpenAPI docs, and full testing.

## Features
- Complete REST API for snapshots, packages, files, config
- Real-time WebSocket updates
- OpenAPI/Swagger documentation
- CORS, rate limiting, security headers
- Input validation and error handling
- Integration tests

## Quick Start
```rust
use uds_api::{create_api_state, start_api_server};
use uds_core::{config::UdsConfig, storage::Database};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = UdsConfig::default();
    let database = Database::new("sqlite:uds.db").await?;
    let state = create_api_state(config, database).await?;
    start_api_server(state, 8080).await?;
    Ok(())
}
```

## API Endpoints
- `GET /health` - Health check
- `GET /api/v1/status` - System status
- `GET/POST /api/v1/snapshots` - List/create snapshots
- `GET /api/v1/snapshots/:id` - Get snapshot details
- `DELETE /api/v1/snapshots/:id` - Delete snapshot
- `GET /api/v1/packages` - List packages
- `GET /api/v1/files` - List tracked files
- `POST /api/v1/sync/trigger` - Trigger sync
- `GET /api/v1/config` - Get configuration
- `GET /ws` - WebSocket connection

## Documentation
- Swagger UI: `http://localhost:8080/swagger-ui`
- OpenAPI JSON: `http://localhost:8080/api-docs/openapi.json`

## Testing
```bash
cargo test --test integration_tests
```

## Response Format
```json
{
  "success": true,
  "data": { ... },
  "error": null,
  "timestamp": "2024-01-15T10:30:00Z"
}
```
