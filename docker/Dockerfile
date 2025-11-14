# Multi-stage Dockerfile for Rust trading bot
FROM rust:1.75-slim as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source tree
COPY src ./src

# Build for release
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy the built executable
COPY --from=builder /app/target/release/kucoin-ultimate-trading-bot /app/bot

# Copy models directory
COPY models /app/models

# Copy config
COPY config /app/config

# Create logs directory
RUN mkdir -p /app/logs

# Set environment
ENV RUST_LOG=info,kucoin_bot=debug

# Run the bot
CMD ["/app/bot"]

