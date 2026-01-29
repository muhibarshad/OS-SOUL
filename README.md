# UDS (OS Soul Transporter) v2

A production-ready CLI tool for Ubuntu that enables seamless OS state transportation and management.

## 🚀 Features

- **CLI Interface**: Powerful command-line tool for system management
- **Background Daemon**: Persistent service for continuous operations
- **Web Dashboard**: Modern Next.js interface for visual management
- **SQLite Database**: Reliable data storage for sessions and configuration
- **REST API**: HTTP API for integration with external tools
- **TypeScript Support**: Full type safety across the stack

## 📁 Project Structure

```
uds-v2/
├── core/                    # Rust workspace
│   ├── uds-cli/            # CLI binary (uds command)
│   ├── uds-daemon/         # Background daemon service
│   ├── uds-core/           # Shared library with core functionality
│   └── uds-api/            # HTTP API library
├── web/                    # Next.js 14 dashboard
│   ├── src/
│   │   ├── app/           # App Router pages
│   │   └── components/    # React components
│   └── package.json
├── packages/              # Build outputs and releases
├── docs/                  # Documentation
├── Cargo.toml            # Rust workspace configuration
└── README.md
```

## 🛠️ Technology Stack

### Backend (Rust)
- **Runtime**: Tokio async runtime
- **CLI**: Clap for command-line parsing
- **Web Framework**: Axum for HTTP API
- **Database**: SQLx with SQLite
- **Serialization**: Serde for JSON handling
- **Logging**: Tracing and tracing-subscriber
- **Error Handling**: Anyhow and thiserror

### Frontend (TypeScript/Next.js)
- **Framework**: Next.js 14 with App Router
- **Styling**: Tailwind CSS
- **Icons**: Lucide React
- **Package Manager**: pnpm

## 🚀 Getting Started

### Prerequisites

- Ubuntu 20.04+ or compatible Linux distribution
- Git

### Installation

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd uds-v2
   ```

2. **Build the Rust components**:
   ```bash
   cargo build --release
   ```

3. **Install the CLI tool**:
   ```bash
   sudo cp target/release/uds /usr/local/bin/
   sudo cp target/release/uds-daemon /usr/local/bin/
   ```

4. **Set up the web dashboard**:
   ```bash
   cd web
   pnpm install
   pnpm build
   ```

### Usage

#### CLI Commands

```bash
# Initialize UDS configuration
uds init

# Start the background daemon
uds start

# Check daemon status
uds status

# Stop the daemon
uds stop

# Show help
uds --help
```

#### Web Dashboard

```bash
cd web
pnpm dev
```

Visit `http://localhost:3000` to access the web interface.

#### API Server

The daemon starts an HTTP API server on port 8080 by default:

```bash
# Health check
curl http://localhost:8080/health

# API status
curl http://localhost:8080/api/v1/status
```

## 🔧 Development

### Setting up Development Environment

1. **Install dependencies**:
   ```bash
   # Install Rust (if not already installed)
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # Install Node.js 20 LTS and pnpm
   curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
   sudo apt-get install -y nodejs
   npm install -g pnpm
   
   # Install system dependencies
   sudo apt install build-essential pkg-config libssl-dev libsqlite3-dev libdbus-1-dev
   ```

2. **Clone and build**:
   ```bash
   git clone <repository-url>
   cd uds-v2
   cargo build
   cd web && pnpm install
   ```

### Development Workflow

```bash
# Run CLI in development
cargo run --bin uds -- <command>

# Run daemon in development
cargo run --bin uds-daemon

# Run tests
cargo test

# Run web dashboard in development
cd web && pnpm dev

# Build for production
cargo build --release
cd web && pnpm build
```

### Code Organization

#### Rust Workspace Structure

- **uds-cli**: Command-line interface with subcommands
- **uds-daemon**: Background service with HTTP API
- **uds-core**: Shared models, database, and configuration
- **uds-api**: HTTP API handlers and routing

#### Frontend Structure

- **App Router**: `/src/app/` contains all pages and layouts
- **Components**: Reusable React components
- **API Integration**: Fetch data from the daemon's REST API

## 📊 Database Schema

The application uses SQLite with the following main entities:

- **TransportSession**: OS state transfer sessions
- **Configuration**: System and user settings
- **Logs**: Operation logs and audit trails

## 🔒 Security Considerations

- Daemon runs with minimal required permissions
- Database encryption for sensitive data
- API authentication and authorization
- Secure inter-process communication

## 🧪 Testing

```bash
# Run all Rust tests
cargo test

# Run with coverage
cargo tarpaulin --out Html

# Run frontend tests
cd web && pnpm test

# Integration tests
cargo test --test integration
```

## 📦 Building and Distribution

### Creating Release Packages

```bash
# Build release binaries
cargo build --release

# Create Debian package
cargo install cargo-deb
cargo deb

# Create tarball
tar -czf uds-v2-$(git describe --tags).tar.gz target/release/uds target/release/uds-daemon
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Commit your changes: `git commit -m 'Add amazing feature'`
4. Push to the branch: `git push origin feature/amazing-feature`
5. Open a Pull Request

### Code Style

- Rust: Use `rustfmt` and `clippy`
- TypeScript: Follow ESLint configuration
- Commits: Use conventional commit messages

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🆘 Support

- **Documentation**: Check the `/docs` directory
- **Issues**: Report bugs on GitHub Issues
- **Discussions**: Use GitHub Discussions for questions

## 🗺️ Roadmap

- [ ] Complete OS state transfer functionality
- [ ] Add web-based configuration management
- [ ] Implement real-time monitoring
- [ ] Add plugin system for extensions
- [ ] Create comprehensive test suite
- [ ] Set up CI/CD pipeline
- [ ] Add containerization support

## 📈 Version History

- **v0.1.0** - Initial development setup with project structure
- **v0.2.0** - Basic CLI and daemon functionality (planned)
- **v1.0.0** - Full production release (planned)

---

**UDS (OS Soul Transporter)** - Moving your OS state, one command at a time. 🚀
