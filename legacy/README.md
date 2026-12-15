# Legacy code (v1 / v2)

Kept for reference only; nothing here is built or shipped.

- `core-v1/`: the first Rust workspace (`uds-core`, `uds-cli`, `uds-daemon`, `uds-api`). It did not compile (87 errors in `uds-core`).
- `uds-daemon-standalone/`: an axum daemon that only returned hard-coded sample data, and whose WebSocket messages did not match the dashboard.
- `uds.sh`, `test_integration.py`: shell prototype and its test.
- `old-root/`: docs, Debian packaging, Docker files and an installer that pointed at releases that never existed.
- `old-workflows/`: CI for the old workspace.

The working implementation is `crates/uds` (see the top-level README).
