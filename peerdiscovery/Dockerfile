# Stage 1: Build rust base image
FROM rust:1.88-slim AS builder
WORKDIR /app
COPY peerdiscovery/ .
RUN cargo build --release

# Stage 2: Run
FROM debian:bookworm-slim
COPY --from=builder /app/target/release/peerdiscovery /usr/local/bin/
CMD ["peerdiscovery"]
