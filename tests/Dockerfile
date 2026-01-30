# UDS Test Environment Dockerfile
# Used for running comprehensive tests in isolated environment

FROM ubuntu:22.04

# Set environment variables
ENV DEBIAN_FRONTEND=noninteractive
ENV RUST_LOG=info
ENV UDS_TEST_MODE=true

# Install system dependencies
RUN apt-get update && apt-get install -y \
    # Build tools
    build-essential \
    pkg-config \
    libssl-dev \
    # Git for testing
    git \
    curl \
    wget \
    # Package managers for testing
    snapd \
    flatpak \
    # System tools
    dconf-cli \
    dbus-x11 \
    xvfb \
    # Test dependencies
    python3 \
    python3-pip \
    # Node.js for web tests
    curl \
    gnupg2 \
    ca-certificates \
    # Clean up
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# Install Node.js for web tests
RUN curl -fsSL https://deb.nodesource.com/setup_18.x | bash - \
    && apt-get install -y nodejs

# Install Python test dependencies
RUN pip3 install pytest requests

# Install Docker CLI (for container tests)
RUN curl -fsSL https://get.docker.com | sh

# Create test user
RUN useradd -m -s /bin/bash uds-test
RUN usermod -aG sudo,docker uds-test

# Set up test directories
WORKDIR /uds
RUN mkdir -p /uds/tests /uds/build /uds/reports

# Copy test files
COPY tests/ /uds/tests/
COPY core/ /uds/core/
COPY web/ /uds/web/
COPY Cargo.toml Cargo.lock /uds/

# Build UDS in release mode for testing
RUN cargo build --release --bins

# Install test dependencies
RUN cd web && npm ci

# Build web interface for testing
RUN cd web && npm run build

# Copy built binaries to system path
RUN cp target/release/uds-cli /usr/local/bin/uds
RUN cp target/release/uds-daemon /usr/local/bin/uds-daemon

# Create test configuration
RUN mkdir -p /etc/uds /var/lib/uds /var/log/uds
COPY config/default.yaml /etc/uds/

# Set permissions
RUN chmod +x /usr/local/bin/uds /usr/local/bin/uds-daemon
RUN chown -R uds-test:uds-test /var/lib/uds /var/log/uds

# Copy test scripts
COPY tests/scripts/ /uds/tests/scripts/
RUN chmod +x /uds/tests/scripts/*.sh

# Switch to test user
USER uds-test

# Initialize UDS for test user
RUN uds init --skip-git

# Expose ports for testing
EXPOSE 3001 8888

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD uds --version || exit 1

# Set default command
CMD ["/uds/tests/scripts/run_all_tests.sh"]
