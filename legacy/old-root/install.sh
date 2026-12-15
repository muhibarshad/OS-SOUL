#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
PACKAGE_NAME="uds"
VERSION="2.0.0"
ARCHITECTURE="amd64"
DOWNLOAD_URL="https://github.com/uds/uds/releases/latest/download/uds_${VERSION}_${ARCHITECTURE}.deb"
TEMP_DIR="/tmp/uds-install"

# Banner
echo -e "${BLUE}"
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                    UDS Installer v2.0.0                    ║"
echo "║              OS Soul Transporter - One-Click              ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo -e "${NC}"

# Check if running as root
if [ "$EUID" -eq 0 ]; then
    echo -e "${RED}❌ This installer should not be run as root${NC}"
    echo "Please run as a regular user. The installer will use sudo when needed."
    exit 1
fi

# Check if UDS is already installed
check_existing() {
    if command -v uds &> /dev/null; then
        local current_version=$(uds --version 2>/dev/null | head -1 || echo "unknown")
        echo -e "${YELLOW}⚠️  UDS is already installed (version: $current_version)${NC}"
        echo -e "${YELLOW}   This will upgrade to version $VERSION${NC}"
        read -p "Continue? (y/N): " -n 1 -r
        echo
        if [[ ! $REPLY =~ ^[Yy]$ ]]; then
            echo "Installation cancelled."
            exit 0
        fi
    fi
}

# Check system requirements
check_requirements() {
    echo -e "${YELLOW}🔍 Checking system requirements...${NC}"
    
    # Check if Ubuntu/Debian
    if [ ! -f /etc/os-release ] || ! grep -q "ubuntu\|debian" /etc/os-release; then
        echo -e "${RED}❌ This installer is designed for Ubuntu/Debian systems${NC}"
        exit 1
    fi
    
    # Check architecture
    local arch=$(uname -m)
    if [ "$arch" != "x86_64" ]; then
        echo -e "${RED}❌ Unsupported architecture: $arch${NC}"
        echo "This installer supports x86_64 (amd64) systems only."
        exit 1
    fi
    
    # Check for required commands
    local required_commands=("curl" "sudo" "apt-get")
    for cmd in "${required_commands[@]}"; do
        if ! command -v "$cmd" &> /dev/null; then
            echo -e "${RED}❌ Required command not found: $cmd${NC}"
            exit 1
        fi
    done
    
    echo -e "${GREEN}✅ System requirements met${NC}"
}

# Install dependencies
install_dependencies() {
    echo -e "${YELLOW}📦 Installing dependencies...${NC}"
    
    # Update package list
    sudo apt-get update
    
    # Install required packages
    sudo apt-get install -y curl wget git dconf-cli libsqlite3-0 systemd
    
    echo -e "${GREEN}✅ Dependencies installed${NC}"
}

# Download package
download_package() {
    echo -e "${YELLOW}⬇️  Downloading UDS package...${NC}"
    
    # Create temp directory
    mkdir -p "$TEMP_DIR"
    
    # Try to download from GitHub releases first
    if curl -s -f -L "$DOWNLOAD_URL" -o "$TEMP_DIR/uds.deb"; then
        echo -e "${GREEN}✅ Downloaded from GitHub releases${NC}"
    else
        # Fallback to alternative URL or local file
        echo -e "${YELLOW}⚠️  GitHub download failed, trying alternative...${NC}"
        
        # Try to find local package if building from source
        if [ -f "uds_${VERSION}_${ARCHITECTURE}.deb" ]; then
            cp "uds_${VERSION}_${ARCHITECTURE}.deb" "$TEMP_DIR/uds.deb"
            echo -e "${GREEN}✅ Using local package${NC}"
        else
            echo -e "${RED}❌ Failed to download UDS package${NC}"
            echo "Please download manually from: https://github.com/uds/uds/releases"
            exit 1
        fi
    fi
}

# Install package
install_package() {
    echo -e "${YELLOW}📥 Installing UDS package...${NC}"
    
    # Install the package
    sudo dpkg -i "$TEMP_DIR/uds.deb"
    
    # Fix any missing dependencies
    sudo apt-get install -f -y
    
    echo -e "${GREEN}✅ UDS package installed${NC}"
}

# Configure for user
configure_user() {
    echo -e "${YELLOW}⚙️  Configuring UDS for user...${NC}"
    
    # Initialize UDS for the current user
    if [ ! -d "$HOME/.uds" ]; then
        uds init --skip-git --no-prompt
        echo -e "${GREEN}✅ UDS initialized for $USER${NC}"
    else
        echo -e "${YELLOW}⚠️  UDS already initialized for $USER${NC}"
    fi
    
    # Enable user services
    if command -v loginctl &> /dev/null; then
        loginctl enable-linger "$USER" 2>/dev/null || true
        echo -e "${GREEN}✅ User services enabled${NC}"
    fi
}

# Start services
start_services() {
    echo -e "${YELLOW}🚀 Starting UDS services...${NC}"
    
    # Enable and start daemon service
    systemctl --user enable uds-daemon.service 2>/dev/null || true
    systemctl --user start uds-daemon.service 2>/dev/null || true
    
    echo -e "${GREEN}✅ Services started${NC}"
}

# Cleanup
cleanup() {
    echo -e "${YELLOW}🧹 Cleaning up...${NC}"
    rm -rf "$TEMP_DIR"
}

# Show success message
show_success() {
    echo -e "${GREEN}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║                    Installation Complete!                   ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
    
    echo -e "${BLUE}🎉 UDS v$VERSION has been successfully installed!${NC}"
    echo ""
    echo -e "${YELLOW}🚀 Quick Start:${NC}"
    echo "  uds init                    # Initialize UDS (already done)"
    echo "  uds snapshot create         # Create your first snapshot"
    echo "  uds snapshot list           # List all snapshots"
    echo "  uds --help                  # Show all commands"
    echo ""
    echo -e "${YELLOW}🌐 Web Interface:${NC}"
    echo "  uds daemon start            # Start the daemon"
    echo "  Open http://localhost:3001  # Access web interface"
    echo ""
    echo -e "${YELLOW}🔧 Service Management:${NC}"
    echo "  systemctl --user status uds-daemon.service  # Check status"
    echo "  systemctl --user restart uds-daemon.service  # Restart service"
    echo ""
    echo -e "${YELLOW}📚 Documentation:${NC}"
    echo "  https://docs.uds.dev         # Official documentation"
    echo "  https://github.com/uds/uds    # GitHub repository"
    echo ""
    echo -e "${GREEN}✨ Happy environment cloning! ✨${NC}"
}

# Error handling
handle_error() {
    echo -e "${RED}❌ Installation failed!${NC}"
    echo "Please check the error messages above and try again."
    echo "For support, visit: https://github.com/uds/uds/issues"
    cleanup
    exit 1
}

# Set up error handling
trap handle_error ERR

# Main installation flow
main() {
    check_existing
    check_requirements
    install_dependencies
    download_package
    install_package
    configure_user
    start_services
    cleanup
    show_success
}

# Run installation
main "$@"
