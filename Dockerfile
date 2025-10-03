# Build stage
FROM rust:1.88-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && \
    apt-get install -y pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml ./

# Copy source code
COPY src ./src

# Build the application in release mode
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && \
    apt-get install -y ca-certificates libssl3 && \
    rm -rf /var/lib/apt/lists/*

# Copy the binary from builder
COPY --from=builder /app/target/release/slack-to-discord-webhooks /app/slack-to-discord-webhooks

# Expose the default port
EXPOSE 3000

# Set default environment variables
ENV LISTEN_ADDR=0.0.0.0:3000
ENV RUST_LOG=slack_to_discord_webhooks=info

# Run the binary
CMD ["/app/slack-to-discord-webhooks"]
