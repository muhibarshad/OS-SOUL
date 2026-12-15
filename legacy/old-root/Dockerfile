# UDS Dockerfile
# OS Soul Transporter - Containerized Deployment

# Build stage
FROM rust:1.75-slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    git \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Install Node.js for web interface
RUN curl -fsSL https://deb.nodesource.com/setup_18.x | bash - \
    && apt-get install -y nodejs \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy Cargo files
COPY Cargo.toml Cargo.lock ./

# Create dummy main.rs to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies
RUN cargo build --release && rm -rf src

# Copy source code
COPY . .

# Build the application
RUN cargo build --release

# Build web interface
RUN cd web && npm ci && npm run build

# Runtime stage
FROM ubuntu:22.04

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    git \
    dconf-cli \
    libsqlite3-0 \
    curl \
    wget \
    ca-certificates \
    systemd \
    && rm -rf /var/lib/apt/lists/*

# Create uds user
RUN useradd -m -s /bin/bash uds

# Set working directory
WORKDIR /app

# Copy binaries from builder stage
COPY --from=builder /app/target/release/uds-cli /usr/local/bin/uds
COPY --from=builder /app/target/release/uds-daemon /usr/local/bin/uds-daemon

# Copy web interface
COPY --from=builder /app/web/dist /usr/share/uds/web

# Copy configuration
COPY config/default.yaml /etc/uds/

# Create necessary directories
RUN mkdir -p /var/lib/uds /var/log/uds /home/uds/.uds && \
    chown -R uds:uds /var/lib/uds /var/log/uds /home/uds/.uds /usr/share/uds

# Copy systemd services
COPY packaging/uds.service /lib/systemd/user/
COPY packaging/uds-daemon.service /lib/systemd/user/

# Set permissions
RUN chmod +x /usr/local/bin/uds /usr/local/bin/uds-daemon && \
    chmod 644 /etc/uds/default.yaml && \
    chmod 644 /lib/systemd/user/*.service

# Switch to uds user
USER uds

# Expose ports
EXPOSE 3001 8888

# Environment variables
ENV RUST_LOG=info
ENV UDS_CONFIG_PATH=/etc/uds/default.yaml
ENV UDS_DATA_PATH=/home/uds/.uds

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3001/health || exit 1

# Labels
LABEL org.opencontainers.image.title="UDS (OS Soul Transporter)"
LABEL org.opencontainers.image.description="Ubuntu development environment synchronization tool"
LABEL org.opencontainers.image.version="2.0.0"
LABEL org.opencontainers.image.vendor="UDS Team"
LABEL org.opencontainers.image.licenses="MIT"

# Default command
CMD ["/usr/local/bin/uds-daemon"]
