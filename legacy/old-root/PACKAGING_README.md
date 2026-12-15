# 📦 UDS Packaging & Distribution Guide

This guide covers the complete packaging and distribution system for UDS (OS Soul Transporter).

## 🏗️ Package Structure

### Debian Package (.deb)
```
uds_2.0.0_amd64.deb
├── usr/bin/uds              # Main CLI binary
├── usr/bin/uds-daemon       # Daemon binary
├── usr/share/uds/web/      # Web interface
├── etc/uds/                 # Configuration files
├── lib/systemd/user/       # User services
├── var/lib/uds/            # System data
└── var/log/uds/            # Log files
```

## 🚀 Quick Installation

### One-Line Installer
```bash
curl -sL https://install.uds.dev | bash
# or
wget -qO- https://install.uds.dev | bash
```

### Debian Package
```bash
wget https://github.com/uds/uds/releases/latest/download/uds_2.0.0_amd64.deb
sudo dpkg -i uds_2.0.0_amd64.deb
sudo apt-get install -f  # Fix dependencies
```

### APT Repository
```bash
# Add repository
echo "deb https://uds.github.io/apt-repo focal main" | sudo tee /etc/apt/sources.list.d/uds.list

# Add GPG key
curl -fsSL https://uds.github.io/apt-repo/gpg-key | sudo apt-key add -

# Install
sudo apt-get update
sudo apt-get install uds
```

## 📋 Building Packages

### Prerequisites
```bash
# Ubuntu/Debian
sudo apt-get install cargo debhelper dh-systemd dpkg-dev

# Build dependencies
sudo apt-get install git dconf-cli libsqlite3-0 systemd
```

### Build Debian Package
```bash
# Clone repository
git clone https://github.com/uds/uds.git
cd uds

# Build package
./build-deb.sh

# Output: uds_2.0.0_amd64.deb
```

### Manual Build Steps
```bash
# 1. Build Rust binaries
cargo build --release --bins

# 2. Build web interface
cd web && npm ci && npm run build && cd ..

# 3. Create package structure
mkdir -p debian/usr/bin debian/usr/share/uds debian/etc/uds

# 4. Copy files
cp target/release/uds-cli debian/usr/bin/uds
cp target/release/uds-daemon debian/usr/bin/
cp -r web/dist debian/usr/share/uds/web/

# 5. Build package
dpkg-deb --build debian uds_2.0.0_amd64.deb
```

## 🔄 Release Process

### Automated Release (GitHub Actions)
1. Tag release: `git tag v2.0.0 && git push origin v2.0.0`
2. GitHub Actions automatically:
   - Runs tests
   - Builds binaries for all platforms
   - Creates Debian package
   - Uploads to GitHub Releases
   - Updates APT repository
   - Deploys documentation

### Manual Release
```bash
# 1. Build all artifacts
./build-deb.sh

# 2. Create GitHub release
gh release create v2.0.0 \
  uds_2.0.0_amd64.deb \
  uds-linux-amd64.tar.gz \
  uds-macos-amd64.tar.gz \
  uds-windows-amd64.tar.gz

# 3. Update APT repository
./setup-apt-repo.sh add-package uds_2.0.0_amd64.deb
./setup-apt-repo.sh create-github-pages
```

## 📁 File Structure

```
uds/
├── debian/                    # Debian packaging files
│   ├── control               # Package metadata
│   ├── changelog             # Version history
│   ├── rules                 # Build instructions
│   ├── postinst              # Post-install script
│   ├── prerm                 # Pre-removal script
│   ├── postrm                # Post-removal script
│   ├── copyright             # License info
│   ├── uds.install           # File installation mapping
│   └── uds-daemon.install    # Daemon file mapping
├── packaging/                # Additional packaging files
│   ├── uds.service           # User service
│   ├── uds-daemon.service    # Daemon service
│   └── man/                  # Manual pages
├── .github/workflows/        # CI/CD workflows
│   └── release.yml           # Release automation
├── build-deb.sh             # Debian build script
├── install.sh               # One-line installer
├── uninstall.sh             # Uninstaller
├── setup-apt-repo.sh        # APT repository setup
└── apt-repo/                # APT repository (generated)
    ├── dists/               # Distribution files
    ├── pool/                # Package pool
    ├── index.html           # Repository homepage
    └── install.sh           # Repository installer
```

## 🔧 Configuration

### Package Metadata (debian/control)
```yaml
Package: uds
Version: 2.0.0
Section: utils
Priority: optional
Architecture: amd64
Depends: git, dconf-cli, libsqlite3-0, systemd
Recommends: build-essential, curl, wget
Suggests: docker.io, podman
Description: OS Soul Transporter
```

### Systemd Services
- **uds.service**: User service for CLI operations
- **uds-daemon.service**: Background daemon for monitoring

### Post-Installation
- Creates system user `uds`
- Initializes database
- Enables user services
- Sets up permissions

## 🌐 Distribution Channels

### GitHub Releases
- **URL**: https://github.com/uds/uds/releases
- **Artifacts**: .deb, .tar.gz binaries
- **Automatic**: Tag-based releases

### APT Repository
- **URL**: https://uds.github.io/apt-repo
- **Supported**: Ubuntu 20.04+ (focal)
- **Updates**: Automatic with releases

### Direct Download
- **Installer**: https://install.uds.dev
- **Package**: Direct .deb download
- **Binaries**: Platform-specific tarballs

## 🧪 Testing

### Package Testing
```bash
# Install locally built package
sudo dpkg -i uds_2.0.0_amd64.deb

# Test installation
uds --version
uds --help

# Test services
systemctl --user status uds-daemon.service

# Test web interface
uds daemon start
curl http://localhost:3001/health
```

### Linting
```bash
# Check package with lintian
lintian uds_2.0.0_amd64.deb

# Check dependencies
apt-cache depends uds
```

## 📊 Package Information

### File Sizes (Approximate)
- **CLI binary**: ~8MB
- **Daemon binary**: ~12MB
- **Web interface**: ~5MB
- **Total package**: ~25MB

### Dependencies
- **Required**: git, dconf-cli, libsqlite3-0, systemd
- **Recommended**: build-essential, curl, wget
- **Suggested**: docker.io, podman

### System Requirements
- **Architecture**: x86_64 (amd64)
- **OS**: Ubuntu 20.04+ / Debian 10+
- **Memory**: 512MB minimum
- **Storage**: 100MB for installation

## 🔄 Updates and Maintenance

### Package Updates
```bash
# Update from APT repository
sudo apt-get update && sudo apt-get upgrade uds

# Update from GitHub
curl -sL https://install.uds.dev | bash

# Manual update
sudo dpkg -i uds_2.0.1_amd64.deb
```

### Repository Maintenance
```bash
# Add new package to repository
./setup-apt-repo.sh add-package uds_2.0.1_amd64.deb

# Regenerate repository files
./setup-apt-repo.sh generate-packages
./setup-apt-repo.sh create-release

# Update GitHub Pages
./setup-apt-repo.sh create-github-pages
```

## 🐛 Troubleshooting

### Common Issues

#### Package Installation Fails
```bash
# Fix broken dependencies
sudo apt-get install -f

# Check package architecture
dpkg --print-architecture
file uds_2.0.0_amd64.deb
```

#### Service Won't Start
```bash
# Check user services
systemctl --user status uds-daemon.service
journalctl --user -u uds-daemon.service

# Check permissions
ls -la ~/.uds/
ls -la /var/lib/uds/
```

#### Web Interface Not Accessible
```bash
# Check if daemon is running
ps aux | grep uds-daemon

# Check port
netstat -tlnp | grep 3001

# Restart daemon
systemctl --user restart uds-daemon.service
```

### Getting Help
- **Documentation**: https://docs.uds.dev
- **Issues**: https://github.com/uds/uds/issues
- **Discussions**: https://github.com/uds/uds/discussions

---

## 📝 License

UDS is released under the MIT License. See the [LICENSE](LICENSE) file for details.

## 🤝 Contributing

Contributions to the packaging system are welcome! Please see the [CONTRIBUTING.md](CONTRIBUTING.md) file for guidelines.

---

**🎉 Thank you for using UDS!** 🚀
