# Build stage
FROM rust:1.75 as builder

WORKDIR /app

# Install dependencies for SQLx
RUN apt-get update && apt-get install -y \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifest files
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY migrations ./migrations

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/agacironet-backend /app/agacironet-backend

# Copy migrations
COPY migrations ./migrations

EXPOSE 3001

CMD ["./agacironet-backend"]

