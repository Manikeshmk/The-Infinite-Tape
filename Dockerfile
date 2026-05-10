# Multi-stage Dockerfile for The Infinite Tape

# Stage 1: Build
FROM rust:1.70 as builder

WORKDIR /app

# Copy source code
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY brainfuck ./brainfuck

# Build optimized release binary
RUN cargo build --release --bins

# Stage 2: Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/infinite-tape /app/infinite-tape
COPY --from=builder /app/brainfuck ./brainfuck
COPY --from=builder /app/docs ./docs
COPY --from=builder /app/examples ./examples

# Set entrypoint
ENTRYPOINT ["/app/infinite-tape"]
CMD ["--mode", "explore"]

# Labels
LABEL maintainer="The Infinite Tape Collective"
LABEL description="An infinite procedural ASCII universe generator powered by Brainfuck"
LABEL version="0.1.0"

# Expose no ports (terminal-only app)
# But document that this is interactive
ENV INTERACTIVE=true
