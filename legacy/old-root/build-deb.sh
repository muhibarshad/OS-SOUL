#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
PACKAGE_NAME="uds"
VERSION="2.0.0"
ARCHITECTURE="amd64"
BUILD_DIR="build-deb"
PACKAGE_DIR="${BUILD_DIR}/debian"

echo -e "${GREEN}🏗️  Building UDS Debian package v${VERSION}${NC}"

# Check dependencies
check_dependencies() {
    echo -e "${YELLOW}📦 Checking dependencies...${NC}"
    
    local deps=("cargo" "dpkg-deb" "dh" "debhelper")
    for dep in "${deps[@]}"; do
        if ! command -v "$dep" &> /dev/null; then
            echo -e "${RED}❌ Missing dependency: $dep${NC}"
            echo "Please install: sudo apt install $dep"
            exit 1
        fi
    done
    
    echo -e "${GREEN}✅ All dependencies found${NC}"
}

# Clean previous builds
clean_build() {
    echo -e "${YELLOW}🧹 Cleaning previous builds...${NC}"
    rm -rf "$BUILD_DIR"
    rm -f "${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb"
    rm -f "${PACKAGE_NAME}-daemon_${VERSION}_${ARCHITECTURE}.deb"
}

# Build Rust binaries
build_binaries() {
    echo -e "${YELLOW}🔨 Building Rust binaries...${NC}"
    
    # Build in release mode
    cargo build --release --bins
    
    # Verify binaries were built
    if [ ! -f "target/release/uds-cli" ]; then
        echo -e "${RED}❌ Failed to build uds-cli${NC}"
        exit 1
    fi
    
    if [ ! -f "target/release/uds-daemon" ]; then
        echo -e "${RED}❌ Failed to build uds-daemon${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}✅ Binaries built successfully${NC}"
}

# Build web interface
build_web() {
    echo -e "${YELLOW}🌐 Building web interface...${NC}"
    
    if [ -d "web" ]; then
        cd web
        npm ci --silent
        npm run build
        cd ..
        
        if [ ! -d "web/dist" ]; then
            echo -e "${YELLOW}⚠️  Web build failed, continuing without web interface${NC}"
        else
            echo -e "${GREEN}✅ Web interface built successfully${NC}"
        fi
    else
        echo -e "${YELLOW}⚠️  Web directory not found, continuing without web interface${NC}"
    fi
}

# Create package structure
create_package_structure() {
    echo -e "${YELLOW}📁 Creating package structure...${NC}"
    
    mkdir -p "$PACKAGE_DIR"
    mkdir -p "$PACKAGE_DIR/DEBIAN"
    mkdir -p "$PACKAGE_DIR/usr/bin"
    mkdir -p "$PACKAGE_DIR/usr/share/uds"
    mkdir -p "$PACKAGE_DIR/usr/share/man/man1"
    mkdir -p "$PACKAGE_DIR/usr/share/bash-completion/completions"
    mkdir -p "$PACKAGE_DIR/usr/share/zsh/vendor-completions"
    mkdir -p "$PACKAGE_DIR/usr/share/fish/vendor_completions.d"
    mkdir -p "$PACKAGE_DIR/etc/uds"
    mkdir -p "$PACKAGE_DIR/lib/systemd/user"
    mkdir -p "$PACKAGE_DIR/var/lib/uds"
    mkdir -p "$PACKAGE_DIR/var/log/uds"
}

# Copy files to package
copy_files() {
    echo -e "${YELLOW}📋 Copying files to package...${NC}"
    
    # Copy binaries
    cp target/release/uds-cli "$PACKAGE_DIR/usr/bin/uds"
    cp target/release/uds-daemon "$PACKAGE_DIR/usr/bin/"
    
    # Copy web interface if built
    if [ -d "web/dist" ]; then
        cp -r web/dist "$PACKAGE_DIR/usr/share/uds/web"
    fi
    
    # Copy configuration
    if [ -f "config/default.yaml" ]; then
        cp config/default.yaml "$PACKAGE_DIR/etc/uds/"
    fi
    
    # Copy systemd services
    cp packaging/uds.service "$PACKAGE_DIR/lib/systemd/user/"
    cp packaging/uds-daemon.service "$PACKAGE_DIR/lib/systemd/user/"
    
    # Generate shell completions
    echo -e "${YELLOW}🔧 Generating shell completions...${NC}"
    target/release/uds-cli completion bash > "$PACKAGE_DIR/usr/share/bash-completion/completions/uds" 2>/dev/null || true
    target/release/uds-cli completion zsh > "$PACKAGE_DIR/usr/share/zsh/vendor-completions/_uds" 2>/dev/null || true
    target/release/uds-cli completion fish > "$PACKAGE_DIR/usr/share/fish/vendor_completions.d/uds.fish" 2>/dev/null || true
    
    # Copy control files
    cp debian/control "$PACKAGE_DIR/DEBIAN/"
    cp debian/postinst "$PACKAGE_DIR/DEBIAN/"
    cp debian/prerm "$PACKAGE_DIR/DEBIAN/"
    cp debian/postrm "$PACKAGE_DIR/DEBIAN/"
    cp debian/copyright "$PACKAGE_DIR/usr/share/doc/uds/"
    
    # Create control file with correct size
    create_control_file
    
    # Set permissions
    chmod +x "$PACKAGE_DIR/usr/bin/uds"
    chmod +x "$PACKAGE_DIR/usr/bin/uds-daemon"
    chmod +x "$PACKAGE_DIR/DEBIAN/postinst"
    chmod +x "$PACKAGE_DIR/DEBIAN/prerm"
    chmod +x "$PACKAGE_DIR/DEBIAN/postrm"
    chmod 644 "$PACKAGE_DIR/etc/uds/default.yaml" 2>/dev/null || true
    chmod 644 "$PACKAGE_DIR/lib/systemd/user/"*.service
}

# Create control file with calculated size
create_control_file() {
    echo -e "${YELLOW}📝 Creating control file...${NC}"
    
    # Calculate installed size
    local installed_size=$(du -s "$PACKAGE_DIR" | cut -f1)
    
    cat > "$PACKAGE_DIR/DEBIAN/control" << EOF
Package: uds
Version: $VERSION
Section: utils
Priority: optional
Architecture: $ARCHITECTURE
Depends: git, dconf-cli, libsqlite3-0, systemd
Recommends: build-essential, curl, wget
Suggests: docker.io, podman
Installed-Size: $installed_size
Maintainer: UDS Team <team@uds.dev>
Description: OS Soul Transporter - Ubuntu development environment synchronization
 UDS captures your entire Ubuntu setup including packages, configurations,
 and desktop settings, allowing you to clone your environment to any machine
 in minutes.
 .
 Features:
  - Complete system snapshot and restore
  - Package management across different Ubuntu versions
  - Desktop settings and configuration synchronization
  - Real-time WebSocket monitoring
  - Web-based management interface
  - CLI and daemon services
 .
 Perfect for developers who need consistent development environments
 across multiple machines or for system administrators managing
 standardized Ubuntu deployments.
EOF
}

# Build the package
build_package() {
    echo -e "${YELLOW}📦 Building Debian package...${NC}"
    
    # Build the package
    dpkg-deb --build "$PACKAGE_DIR" "${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb"
    
    # Verify package
    if [ ! -f "${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb" ]; then
        echo -e "${RED}❌ Package build failed${NC}"
        exit 1
    fi
    
    # Get package info
    local package_size=$(du -h "${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb" | cut -f1)
    
    echo -e "${GREEN}✅ Package built successfully!${NC}"
    echo -e "${GREEN}📄 Package: ${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb ($package_size)${NC}"
}

# Test package
test_package() {
    echo -e "${YELLOW}🧪 Testing package...${NC}"
    
    # Check package with lintian if available
    if command -v lintian &> /dev/null; then
        lintian "${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb" || echo -e "${YELLOW}⚠️  Lintian warnings found${NC}"
    else
        echo -e "${YELLOW}⚠️  lintian not available, skipping package checks${NC}"
    fi
    
    # Check package contents
    dpkg -c "${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb" | head -20
    
    echo -e "${GREEN}✅ Package test completed${NC}"
}

# Show installation instructions
show_instructions() {
    echo -e "${GREEN}🎉 Build completed successfully!${NC}"
    echo ""
    echo -e "${YELLOW}📦 Installation:${NC}"
    echo "  sudo dpkg -i ${PACKAGE_NAME}_${VERSION}_${ARCHITECTURE}.deb"
    echo "  sudo apt-get install -f  # Fix dependencies if needed"
    echo ""
    echo -e "${YELLOW}🚀 Quick start:${NC}"
    echo "  uds init                    # Initialize UDS"
    echo "  uds snapshot create         # Create snapshot"
    echo "  uds --help                  # Show help"
    echo ""
    echo -e "${YELLOW}🌐 Web interface:${NC}"
    echo "  uds daemon start            # Start daemon"
    echo "  Open http://localhost:3001  # Access web UI"
    echo ""
    echo -e "${YELLOW}🔧 Services:${NC}"
    echo "  systemctl --user enable uds-daemon.service  # Enable auto-start"
    echo "  systemctl --user start uds-daemon.service   # Start service"
    echo ""
}

# Main execution
main() {
    check_dependencies
    clean_build
    build_binaries
    build_web
    create_package_structure
    copy_files
    build_package
    test_package
    show_instructions
}

# Run main function
main "$@"
