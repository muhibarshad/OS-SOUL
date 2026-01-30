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

# Banner
echo -e "${BLUE}"
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                  UDS Uninstaller v2.0.0                    ║"
echo "║              OS Soul Transporter - Complete Removal         ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo -e "${NC}"

# Check if running as root
if [ "$EUID" -eq 0 ]; then
    echo -e "${RED}❌ This uninstaller should not be run as root${NC}"
    echo "Please run as a regular user. The uninstaller will use sudo when needed."
    exit 1
fi

# Check if UDS is installed
check_installed() {
    if ! command -v uds &> /dev/null; then
        echo -e "${YELLOW}⚠️  UDS is not installed${NC}"
        echo "Nothing to uninstall."
        exit 0
    fi
    
    local current_version=$(uds --version 2>/dev/null | head -1 || echo "unknown")
    echo -e "${YELLOW}📋 Found UDS version: $current_version${NC}"
}

# Stop services
stop_services() {
    echo -e "${YELLOW}🛑 Stopping UDS services...${NC}"
    
    # Stop user services
    systemctl --user stop uds-daemon.service 2>/dev/null || true
    systemctl --user stop uds.service 2>/dev/null || true
    
    # Disable user services
    systemctl --user disable uds-daemon.service 2>/dev/null || true
    systemctl --user disable uds.service 2>/dev/null || true
    
    # Stop system services if running
    sudo systemctl stop uds-daemon.service 2>/dev/null || true
    sudo systemctl stop uds.service 2>/dev/null || true
    
    echo -e "${GREEN}✅ Services stopped${NC}"
}

# Backup user data (optional)
backup_data() {
    echo -e "${YELLOW}💾 Do you want to backup your UDS data?${NC}"
    echo "This will save your snapshots and configuration to ~/uds-backup.tar.gz"
    read -p "Backup data? (y/N): " -n 1 -r
    echo
    
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        if [ -d "$HOME/.uds" ]; then
            local backup_file="$HOME/uds-backup-$(date +%Y%m%d-%H%M%S).tar.gz"
            tar -czf "$backup_file" -C "$HOME" .uds
            echo -e "${GREEN}✅ Data backed up to: $backup_file${NC}"
        else
            echo -e "${YELLOW}⚠️  No UDS data found to backup${NC}"
        fi
    fi
}

# Remove package
remove_package() {
    echo -e "${YELLOW}🗑️  Removing UDS package...${NC}"
    
    # Remove the package
    sudo apt-get remove --purge -y uds uds-daemon 2>/dev/null || true
    sudo apt-get remove --purge -y uds 2>/dev/null || true
    
    # Remove any remaining configuration
    sudo apt-get autoremove -y
    
    echo -e "${GREEN}✅ Package removed${NC}"
}

# Remove user data
remove_user_data() {
    echo -e "${YELLOW}🗑️  Do you want to remove all UDS user data?${NC}"
    echo "This will permanently delete all snapshots and configuration."
    echo "This action cannot be undone!"
    read -p "Remove user data? (y/N): " -n 1 -r
    echo
    
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        # Remove user data directory
        if [ -d "$HOME/.uds" ]; then
            rm -rf "$HOME/.uds"
            echo -e "${GREEN}✅ User data removed${NC}"
        fi
        
        # Remove system data directories
        sudo rm -rf /var/lib/uds 2>/dev/null || true
        sudo rm -rf /var/log/uds 2>/dev/null || true
        
        echo -e "${GREEN}✅ System data removed${NC}"
    else
        echo -e "${YELLOW}⚠️  User data preserved in ~/.uds${NC}"
    fi
}

# Clean up remaining files
cleanup_files() {
    echo -e "${YELLOW}🧹 Cleaning up remaining files...${NC}"
    
    # Remove systemd user services
    rm -f "$HOME/.config/systemd/user/uds.service" 2>/dev/null || true
    rm -f "$HOME/.config/systemd/user/uds-daemon.service" 2>/dev/null || true
    
    # Reload systemd
    systemctl --user daemon-reload 2>/dev/null || true
    sudo systemctl daemon-reload 2>/dev/null || true
    
    # Remove shell completions
    sudo rm -f /usr/share/bash-completion/completions/uds 2>/dev/null || true
    sudo rm -f /usr/share/zsh/vendor-completions/_uds 2>/dev/null || true
    sudo rm -f /usr/share/fish/vendor_completions.d/uds.fish 2>/dev/null || true
    
    # Remove man pages
    sudo rm -f /usr/share/man/man1/uds.1.gz 2>/dev/null || true
    sudo rm -f /usr/share/man/man1/uds-daemon.8.gz 2>/dev/null || true
    
    echo -e "${GREEN}✅ Cleanup completed${NC}"
}

# Show completion message
show_completion() {
    echo -e "${GREEN}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║                   Uninstallation Complete!                  ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
    
    echo -e "${BLUE}🗑️  UDS has been completely removed from your system${NC}"
    echo ""
    echo -e "${YELLOW}📝 Notes:${NC}"
    echo "  • All UDS services have been stopped and disabled"
    echo "  • Package files have been removed"
    echo "  • System directories have been cleaned up"
    echo ""
    echo -e "${YELLOW}🔄 To reinstall UDS:${NC}"
    echo "  curl -sL https://install.uds.dev | bash"
    echo "  # Or: wget -qO- https://install.uds.dev | bash"
    echo ""
    echo -e "${GREEN}✨ Thank you for using UDS! ✨${NC}"
}

# Error handling
handle_error() {
    echo -e "${RED}❌ Uninstallation failed!${NC}"
    echo "Please check the error messages above and try again."
    echo "For support, visit: https://github.com/uds/uds/issues"
    exit 1
}

# Set up error handling
trap handle_error ERR

# Main uninstallation flow
main() {
    check_installed
    stop_services
    backup_data
    remove_package
    remove_user_data
    cleanup_files
    show_completion
}

# Run uninstallation
main "$@"
