# Development Commands Cheat Sheet

## Quick Start Commands

### Rust Development
```bash
# Build all workspace members
cargo build

# Build with optimizations
cargo build --release

# Run CLI in development
cargo run --bin uds -- --help
cargo run --bin uds -- init
cargo run --bin uds -- status

# Run daemon in development
cargo run --bin uds-daemon

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy

# Clean build artifacts
cargo clean
```

### Frontend Development
```bash
cd web

# Install dependencies
pnpm install

# Start development server
pnpm dev

# Build for production
pnpm build

# Run tests
pnpm test

# Lint code
pnpm lint

# Format code
pnpm format

# Type check
pnpm type-check
```

### Database Operations
```bash
# The database will be created automatically at uds.db
# To view database contents:
sqlite3 uds.db ".tables"
sqlite3 uds.db "SELECT * FROM transport_sessions;"
```

### Git Workflow
```bash
# Check status
git status

# Add all changes
git add .

# Commit with conventional message
git commit -m "feat: add new feature"

# Push changes
git push origin main

# Create new branch
git checkout -b feature/new-feature
```

### System Service (Future)
```bash
# Install as system service (when implemented)
sudo cp scripts/uds-daemon.service /etc/systemd/system/
sudo systemctl enable uds-daemon
sudo systemctl start uds-daemon
sudo systemctl status uds-daemon
```

## Environment Variables

```bash
# Database URL
export UDS_DATABASE_URL="sqlite:uds.db"

# Daemon port
export UDS_DAEMON_PORT="8080"

# Log level
export UDS_LOG_LEVEL="info"  # debug, info, warn, error
```

## Testing Commands

```bash
# Run all tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run integration tests
cargo test --test integration

# Run with coverage (requires cargo-tarpaulin)
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

## Performance Profiling

```bash
# Build with profiling
cargo build --release

# Profile with perf (Linux)
perf record --call-graph=dwarf target/release/uds-daemon
perf report

# Memory profiling
valgrind --tool=massif target/release/uds-daemon
```

## Debugging

```bash
# Debug with gdb
gdb target/debug/uds-daemon

# Debug with rust-gdb
rust-gdb target/debug/uds-daemon

# Print debug info
RUST_LOG=debug cargo run --bin uds-daemon
```

## Useful Aliases (add to ~/.bashrc or ~/.zshrc)

```bash
# UDS development aliases
alias uds-dev="cd ~/uds-v2"
alias uds-build="cargo build --release"
alias uds-test="cargo test"
alias uds-cli="cargo run --bin uds --"
alias uds-daemon="cargo run --bin uds-daemon"
alias uds-web="cd web && pnpm dev"
```

## Project Structure Navigation

```bash
# Quick navigation functions
uds-core() { cd ~/uds-v2/core/uds-core; }
uds-cli() { cd ~/uds-v2/core/uds-cli; }
uds-daemon() { cd ~/uds-v2/core/uds-daemon; }
uds-api() { cd ~/uds-v2/core/uds-api; }
uds-web() { cd ~/uds-v2/web; }
uds-root() { cd ~/uds-v2; }
```
