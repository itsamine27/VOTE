# --- Stage 1: Build the binary with a dynamically updated Rust compiler ---
FROM rust:1.85-slim AS builder
WORKDIR /app

# Install compilation essentials and curl to pull the latest toolchain updates
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    build-essential \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Force rustup to fetch and activate the absolute newest stable Rust toolchain (e.g., 1.94+)
RUN rustup default stable

# Copy your source manifests and files
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Compile the release binary using the upgraded compiler toolchain
RUN cargo build --release

# --- Stage 2: High-Performance Runtime Environment ---
FROM debian:bookworm-slim
WORKDIR /app

# Install runtime security packages and dynamic libraries
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

# Bring over the binary from the compiler stage
COPY --from=builder /app/target/release/vote /app/vote

EXPOSE 3000
CMD ["/app/vote"]