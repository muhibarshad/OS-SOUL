#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
REPO_DIR="apt-repo"
DISTRIBUTION="focal"
COMPONENT="main"
ARCHITECTURE="amd64"

# Banner
echo -e "${BLUE}"
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                UDS APT Repository Setup                     ║"
echo "║              Create and manage APT repository               ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo -e "${NC}"

# Create repository structure
create_structure() {
    echo -e "${YELLOW}📁 Creating APT repository structure...${NC}"
    
    mkdir -p "$REPO_DIR/dists/$DISTRIBUTION/$COMPONENT/binary-$ARCHITECTURE"
    mkdir -p "$REPO_DIR/pool/$COMPONENT/u/uds"
    
    echo -e "${GREEN}✅ Repository structure created${NC}"
}

# Add package to repository
add_package() {
    local package_file="$1"
    
    if [ -z "$package_file" ]; then
        echo -e "${RED}❌ Please specify a .deb package file${NC}"
        echo "Usage: $0 add-package <package.deb>"
        exit 1
    fi
    
    if [ ! -f "$package_file" ]; then
        echo -e "${RED}❌ Package file not found: $package_file${NC}"
        exit 1
    fi
    
    echo -e "${YELLOW}📦 Adding package to repository...${NC}"
    
    # Copy package to pool
    cp "$package_file" "$REPO_DIR/pool/$COMPONENT/u/uds/"
    
    # Generate Packages file
    generate_packages
    
    echo -e "${GREEN}✅ Package added to repository${NC}"
}

# Generate Packages files
generate_packages() {
    echo -e "${YELLOW}📋 Generating Packages files...${NC}"
    
    cd "$REPO_DIR"
    
    # Generate uncompressed Packages file
    dpkg-scanpackages pool/$COMPONENT /dev/null > "dists/$DISTRIBUTION/$COMPONENT/binary-$ARCHITECTURE/Packages"
    
    # Generate compressed Packages file
    gzip -c "dists/$DISTRIBUTION/$COMPONENT/binary-$ARCHITECTURE/Packages" > "dists/$DISTRIBUTION/$COMPONENT/binary-$ARCHITECTURE/Packages.gz"
    
    cd ..
    
    echo -e "${GREEN}✅ Packages files generated${NC}"
}

# Create Release files
create_release() {
    echo -e "${YELLOW}🏷️  Creating Release files...${NC}"
    
    cd "$REPO_DIR"
    
    # Create Release file
    cat > "dists/$DISTRIBUTION/Release" << EOF
Origin: UDS APT Repository
Label: UDS Repository
Suite: $DISTRIBUTION
Version: 1.0
Codename: $DISTRIBUTION
Date: $(date -R)
Architectures: $ARCHITECTURE
Components: $COMPONENT
Description: UDS (OS Soul Transporter) APT repository
MD5Sum:
EOF
    
    # Add MD5 checksums
    find "dists/$DISTRIBUTION/$COMPONENT/binary-$ARCHITECTURE" -type f -exec md5sum {} \; | \
    while read checksum file; do
        size=$(stat -c%s "$file")
        echo " $checksum $size $(basename $file)" >> "dists/$DISTRIBUTION/Release"
    done
    
    # Add SHA256 checksums
    echo "SHA256:" >> "dists/$DISTRIBUTION/Release"
    find "dists/$DISTRIBUTION/$COMPONENT/binary-$ARCHITECTURE" -type f -exec sha256sum {} \; | \
    while read checksum file; do
        size=$(stat -c%s "$file")
        echo " $checksum $size $(basename $file)" >> "dists/$DISTRIBUTION/Release"
    done
    
    cd ..
    
    echo -e "${GREEN}✅ Release file created${NC}"
}

# Sign Release file (optional)
sign_release() {
    echo -e "${YELLOW}✍️  Signing Release file...${NC}"
    
    if [ ! -f "$REPO_DIR/dists/$DISTRIBUTION/Release.gpg" ]; then
        echo -e "${YELLOW}⚠️  No GPG key found for signing${NC}"
        echo "To sign the repository, create a GPG key and run:"
        echo "  gpg --default-key your@email.com --armor --output $REPO_DIR/dists/$DISTRIBUTION/Release.gpg --detach-sig $REPO_DIR/dists/$DISTRIBUTION/Release"
        return
    fi
    
    # Sign with existing key
    gpg --armor --output "$REPO_DIR/dists/$DISTRIBUTION/Release.gpg" --detach-sig "$REPO_DIR/dists/$DISTRIBUTION/Release"
    
    echo -e "${GREEN}✅ Release file signed${NC}"
}

# Generate installation script
generate_install_script() {
    echo -e "${YELLOW}📜 Generating installation script...${NC}"
    
    cat > "$REPO_DIR/install.sh" << 'EOF'
#!/bin/bash
set -e

# UDS APT Repository Installation Script
REPO_URL="https://uds.github.io/apt-repo"
DISTRIBUTION="focal"
COMPONENT="main"

# Add repository
echo "Adding UDS APT repository..."
echo "deb $REPO_URL $DISTRIBUTION $COMPONENT" | sudo tee /etc/apt/sources.list.d/uds.list

# Add GPG key
echo "Adding GPG key..."
curl -fsSL "$REPO_URL/gpg-key" | sudo apt-key add - 2>/dev/null || \
wget -qO- "$REPO_URL/gpg-key" | sudo apt-key add -

# Update package list
echo "Updating package list..."
sudo apt-get update

# Install UDS
echo "Installing UDS..."
sudo apt-get install -y uds

echo "UDS installed successfully!"
echo "Run 'uds --help' to get started."
EOF
    
    chmod +x "$REPO_DIR/install.sh"
    
    echo -e "${GREEN}✅ Installation script generated${NC}"
}

# Create GitHub Pages structure
create_github_pages() {
    echo -e "${YELLOW}🌐 Creating GitHub Pages structure...${NC}"
    
    # Create index.html
    cat > "$REPO_DIR/index.html" << EOF
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>UDS APT Repository</title>
    <style>
        body { font-family: Arial, sans-serif; max-width: 800px; margin: 0 auto; padding: 20px; }
        .header { text-align: center; margin-bottom: 40px; }
        .install { background: #f5f5f5; padding: 20px; border-radius: 5px; margin: 20px 0; }
        .code { background: #333; color: #fff; padding: 10px; border-radius: 3px; font-family: monospace; }
        .footer { text-align: center; margin-top: 40px; color: #666; }
    </style>
</head>
<body>
    <div class="header">
        <h1>🚀 UDS APT Repository</h1>
        <p>OS Soul Transporter - Ubuntu development environment synchronization</p>
    </div>
    
    <div class="install">
        <h2>📦 Quick Installation</h2>
        <p>Add the repository and install UDS:</p>
        <div class="code">
            curl -fsSL https://uds.github.io/apt-repo/install.sh | bash
        </div>
    </div>
    
    <div class="install">
        <h2>🔧 Manual Installation</h2>
        <p>Add the repository:</p>
        <div class="code">
            echo "deb https://uds.github.io/apt-repo focal main" | sudo tee /etc/apt/sources.list.d/uds.list<br>
            curl -fsSL https://uds.github.io/apt-repo/gpg-key | sudo apt-key add -<br>
            sudo apt-get update
        </div>
        <p>Install UDS:</p>
        <div class="code">
            sudo apt-get install uds
        </div>
    </div>
    
    <div class="footer">
        <p>
            <a href="https://github.com/uds/uds">GitHub Repository</a> |
            <a href="https://docs.uds.dev">Documentation</a>
        </p>
    </div>
</body>
</html>
EOF
    
    echo -e "${GREEN}✅ GitHub Pages structure created${NC}"
}

# Show repository info
show_info() {
    echo -e "${BLUE}📋 Repository Information:${NC}"
    echo ""
    echo -e "${YELLOW}Repository URL:${NC} https://uds.github.io/apt-repo"
    echo -e "${YELLOW}Distribution:${NC} $DISTRIBUTION"
    echo -e "${YELLOW}Component:${NC} $COMPONENT"
    echo -e "${YELLOW}Architecture:${NC} $ARCHITECTURE"
    echo ""
    echo -e "${YELLOW}Add to system:${NC}"
    echo "  echo 'deb https://uds.github.io/apt-repo $DISTRIBUTION $COMPONENT' | sudo tee /etc/apt/sources.list.d/uds.list"
    echo "  curl -fsSL https://uds.github.io/apt-repo/gpg-key | sudo apt-key add -"
    echo "  sudo apt-get update"
    echo "  sudo apt-get install uds"
    echo ""
}

# Help message
show_help() {
    echo "UDS APT Repository Management"
    echo ""
    echo "Usage: $0 <command> [options]"
    echo ""
    echo "Commands:"
    echo "  init                    Initialize repository structure"
    echo "  add-package <file>      Add .deb package to repository"
    echo "  generate-packages       Generate Packages files"
    echo "  create-release          Create Release files"
    echo "  sign-release            Sign Release files"
    echo "  generate-install        Generate installation script"
    echo "  create-github-pages     Create GitHub Pages structure"
    echo "  info                    Show repository information"
    echo "  all                     Run all setup steps"
    echo ""
    echo "Examples:"
    echo "  $0 init"
    echo "  $0 add-package uds_2.0.0_amd64.deb"
    echo "  $0 all"
}

# Main execution
main() {
    case "${1:-help}" in
        init)
            create_structure
            ;;
        add-package)
            add_package "$2"
            ;;
        generate-packages)
            generate_packages
            ;;
        create-release)
            create_release
            ;;
        sign-release)
            sign_release
            ;;
        generate-install)
            generate_install_script
            ;;
        create-github-pages)
            create_github_pages
            ;;
        info)
            show_info
            ;;
        all)
            create_structure
            generate_packages
            create_release
            generate_install_script
            create_github_pages
            show_info
            ;;
        help|--help|-h)
            show_help
            ;;
        *)
            echo -e "${RED}❌ Unknown command: $1${NC}"
            show_help
            exit 1
            ;;
    esac
}

# Run main function
main "$@"
